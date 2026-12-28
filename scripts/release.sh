#!/usr/bin/env bash
set -euo pipefail

# Build, verify, and publish a HackerOne release.
# Usage: scripts/release.sh <version> [notes-file] [--dry-run]

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd -- "$SCRIPT_DIR/.." && pwd)"
CALLER_PWD="$PWD"

DRY_RUN=0
VERSION=""
NOTES_FILE=""
TMP_DIR=""

log()  { printf '[release] %s\n' "$*"; }
step() { printf '\n[release] == %s ==\n' "$*"; }
warn() { printf '[release] warning: %s\n' "$*" >&2; }
die()  { printf '[release] error: %s\n' "$*" >&2; exit 1; }

cleanup() {
  if [[ -n "${TMP_DIR:-}" && -d "$TMP_DIR" ]]; then
    rm -rf -- "$TMP_DIR"
  fi
}
trap cleanup EXIT
trap 'printf "[release] error: command failed at line %s: %s\n" "$LINENO" "$BASH_COMMAND" >&2' ERR

usage() {
  cat <<'EOF'
Usage: scripts/release.sh <version> [notes-file] [options]

Build, verify, and publish a HackerOne release.

Arguments:
  version              Release version without a leading "v" (for example 0.3.0).
  notes-file           Optional Markdown release notes. When omitted, the matching
                       CHANGELOG.md section is used, or a short generated note.

Options:
  --notes-file <file>  Same as the positional notes-file argument.
  --dry-run            Validate inputs and print the plan without building,
                       uploading, or modifying files.
  -h, --help           Show this help.

Environment:
  RUNE_ANDROID_KEYSTORE, RUNE_ANDROID_STORE_PASS, RUNE_ANDROID_KEY_ALIAS, and
  RUNE_ANDROID_KEY_PASS are passed through to Rune for release signing.
  ANDROID_HOME / ANDROID_SDK_ROOT, ANDROID_NDK_LATEST_HOME / ANDROID_NDK_HOME,
  and JAVA_HOME are auto-detected when unset.
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    -h|--help)
      usage
      exit 0
      ;;
    --dry-run)
      DRY_RUN=1
      shift
      ;;
    --notes-file)
      [[ $# -ge 2 ]] || die "--notes-file requires a path"
      NOTES_FILE="$2"
      shift 2
      ;;
    --notes-file=*)
      NOTES_FILE="${1#*=}"
      shift
      ;;
    --)
      shift
      while [[ $# -gt 0 ]]; do
        if [[ -z "$VERSION" ]]; then
          VERSION="$1"
        elif [[ -z "$NOTES_FILE" ]]; then
          NOTES_FILE="$1"
        else
          die "Unexpected argument: $1"
        fi
        shift
      done
      ;;
    -*)
      die "Unknown option: $1 (try --help)"
      ;;
    *)
      if [[ -z "$VERSION" ]]; then
        VERSION="$1"
      elif [[ -z "$NOTES_FILE" ]]; then
        NOTES_FILE="$1"
      else
        die "Unexpected argument: $1"
      fi
      shift
      ;;
  esac
done

if [[ -z "$VERSION" ]]; then
  usage >&2
  die "Missing release version"
fi

VERSION="${VERSION#v}"
if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+([.-][0-9A-Za-z.-]+)?$ ]]; then
  die "Invalid version '$VERSION' (expected X.Y.Z, for example 0.3.0)"
fi
TAG="v${VERSION}"

cd -- "$ROOT_DIR"

if [[ -n "$NOTES_FILE" ]]; then
  if [[ "$NOTES_FILE" != /* ]]; then
    if [[ -f "$CALLER_PWD/$NOTES_FILE" ]]; then
      NOTES_FILE="$CALLER_PWD/$NOTES_FILE"
    elif [[ -f "$ROOT_DIR/$NOTES_FILE" ]]; then
      NOTES_FILE="$ROOT_DIR/$NOTES_FILE"
    fi
  fi
  [[ -f "$NOTES_FILE" ]] || die "Release notes file not found: $NOTES_FILE"
  [[ -s "$NOTES_FILE" ]] || die "Release notes file is empty: $NOTES_FILE"
fi

TMP_DIR="$(mktemp -d "${TMPDIR:-/tmp}/h1-release.XXXXXX")"

step "Preflight checks"

git rev-parse --is-inside-work-tree >/dev/null 2>&1 || die "Not inside a git work tree: $ROOT_DIR"

if [[ -n "$(git status --porcelain)" ]]; then
  git status --short >&2
  die "Git working tree is not clean; commit or stash changes before releasing."
fi

BRANCH="$(git branch --show-current 2>/dev/null || true)"
BRANCH="${BRANCH:-detached}"
HEAD_SHA="$(git rev-parse HEAD)"
log "Git tree is clean ($BRANCH @ $(git rev-parse --short HEAD))"

CARGO_VERSION="$(python3 - <<'PY'
import tomllib
with open("Cargo.toml", "rb") as f:
    data = tomllib.load(f)
print(data["package"]["version"])
PY
)"
MANIFEST_VERSION="$(sed -n 's/.*android:versionName="\([^"]*\)".*/\1/p' AndroidManifest.xml | head -n 1)"
VERSION_CODE="$(sed -n 's/.*android:versionCode="\([^"]*\)".*/\1/p' AndroidManifest.xml | head -n 1)"

[[ "$CARGO_VERSION" == "$VERSION" ]] || die "Cargo.toml version is '$CARGO_VERSION', expected '$VERSION'"
[[ "$MANIFEST_VERSION" == "$VERSION" ]] || die "AndroidManifest.xml versionName is '$MANIFEST_VERSION', expected '$VERSION'"
[[ "$VERSION_CODE" =~ ^[0-9]+$ ]] || die "AndroidManifest.xml versionCode '$VERSION_CODE' is not an integer"

if [[ -f Cargo.lock ]]; then
  LOCK_VERSION="$(python3 - <<'PY'
import tomllib
with open("Cargo.lock", "rb") as f:
    data = tomllib.load(f)
for pkg in data.get("package", []):
    if pkg.get("name") == "h1-mobile":
        print(pkg.get("version", ""))
        break
PY
)"
  if [[ -n "$LOCK_VERSION" && "$LOCK_VERSION" != "$VERSION" ]]; then
    die "Cargo.lock h1-mobile version is '$LOCK_VERSION', expected '$VERSION' (run cargo check to refresh Cargo.lock)"
  fi
fi
log "Version matches: Cargo.toml=$CARGO_VERSION AndroidManifest=$MANIFEST_VERSION (versionCode=$VERSION_CODE)"

for cmd in git python3 cargo rune gh sha256sum unzip; do
  command -v "$cmd" >/dev/null 2>&1 || die "Required command not found: $cmd"
done

if [[ -z "${ANDROID_HOME:-}" && -z "${ANDROID_SDK_ROOT:-}" ]]; then
  for candidate in "$HOME/Android/Sdk" "$HOME/Library/Android/sdk" "/opt/android-sdk" "/usr/lib/android-sdk"; do
    if [[ -d "$candidate" ]]; then
      export ANDROID_HOME="$candidate"
      break
    fi
  done
fi
if [[ -z "${ANDROID_HOME:-}" && -n "${ANDROID_SDK_ROOT:-}" ]]; then
  export ANDROID_HOME="$ANDROID_SDK_ROOT"
fi
if [[ -z "${ANDROID_SDK_ROOT:-}" && -n "${ANDROID_HOME:-}" ]]; then
  export ANDROID_SDK_ROOT="$ANDROID_HOME"
fi
[[ -n "${ANDROID_HOME:-}" && -d "$ANDROID_HOME" ]] || die "Android SDK not found; set ANDROID_HOME or ANDROID_SDK_ROOT"

if [[ -z "${ANDROID_NDK_LATEST_HOME:-}" && -z "${ANDROID_NDK_HOME:-}" && -d "$ANDROID_HOME/ndk" ]]; then
  latest_ndk="$(find "$ANDROID_HOME/ndk" -mindepth 1 -maxdepth 1 -type d 2>/dev/null | sort -V | tail -n 1 || true)"
  if [[ -n "$latest_ndk" ]]; then
    export ANDROID_NDK_LATEST_HOME="$latest_ndk"
  fi
fi
NDK_DIR="${ANDROID_NDK_LATEST_HOME:-${ANDROID_NDK_HOME:-}}"
[[ -n "$NDK_DIR" && -d "$NDK_DIR" ]] || die "Android NDK not found; set ANDROID_NDK_LATEST_HOME or ANDROID_NDK_HOME"

if ! command -v javac >/dev/null 2>&1; then
  for candidate in "${JAVA_HOME:-}" /usr/lib/jvm/java-21-openjdk /usr/lib/jvm/java-21-openjdk-amd64 /usr/lib/jvm/default; do
    if [[ -n "$candidate" && -x "$candidate/bin/javac" ]]; then
      export JAVA_HOME="$candidate"
      export PATH="$JAVA_HOME/bin:$PATH"
      break
    fi
  done
fi
command -v javac >/dev/null 2>&1 || die "javac not found; set JAVA_HOME to a JDK (JDK 21 recommended)"

find_build_tool() {
  local name="$1"
  if [[ -n "${ANDROID_HOME:-}" && -d "$ANDROID_HOME/build-tools" ]]; then
    local bt
    bt="$(find "$ANDROID_HOME/build-tools" -mindepth 1 -maxdepth 1 -type d 2>/dev/null | sort -V | tail -n 1 || true)"
    if [[ -n "$bt" && -x "$bt/$name" ]]; then
      printf '%s\n' "$bt/$name"
      return 0
    fi
  fi
  command -v "$name" 2>/dev/null || return 1
}
APKSIGNER="$(find_build_tool apksigner || true)"
ZIPALIGN="$(find_build_tool zipalign || true)"
[[ -n "$APKSIGNER" ]] || die "apksigner not found (install Android build-tools or add it to PATH)"
[[ -n "$ZIPALIGN" ]] || die "zipalign not found (install Android build-tools or add it to PATH)"
ELF_READER="$(command -v llvm-readelf || command -v readelf || true)"
[[ -n "$ELF_READER" ]] || die "llvm-readelf or readelf not found"

if command -v rustup >/dev/null 2>&1; then
  installed_targets="$(rustup target list --installed 2>/dev/null || true)"
  for target in aarch64-linux-android x86_64-linux-android; do
    if ! printf '%s\n' "$installed_targets" | grep -qx "$target"; then
      die "Rust target '$target' is not installed; run: rustup target add $target"
    fi
  done
fi

REMOTE_URL="$(git remote get-url origin 2>/dev/null || true)"
REPO="${RELEASE_REPO:-}"
if [[ -z "$REPO" ]]; then
  case "$REMOTE_URL" in
    git@github.com:*) REPO="${REMOTE_URL#git@github.com:}" ;;
    https://github.com/*) REPO="${REMOTE_URL#https://github.com/}" ;;
    ssh://git@github.com/*) REPO="${REMOTE_URL#ssh://git@github.com/}" ;;
    *) REPO="1hehaq/h1app" ;;
  esac
  REPO="${REPO%.git}"
fi
GH_REPO="$REPO"
if [[ "$DRY_RUN" -eq 0 ]]; then
  GH_REPO="$(gh repo view "$REPO" --json nameWithOwner -q .nameWithOwner 2>/dev/null || printf '%s' "$REPO")"
fi
log "GitHub repository: $REPO (gh target: $GH_REPO)"

if ! gh auth status >/dev/null 2>&1; then
  if [[ "$DRY_RUN" -eq 1 ]]; then
    warn "gh is not authenticated; publishing would fail until you run 'gh auth login'"
  else
    die "gh is not authenticated; run 'gh auth login' first"
  fi
fi

if ! git branch -r --contains "$HEAD_SHA" 2>/dev/null | grep -q .; then
  warn "HEAD ($(git rev-parse --short HEAD)) is not contained in any remote-tracking branch; push it before creating the release"
fi

if [[ -z "$NOTES_FILE" ]]; then
  NOTES_FILE="$TMP_DIR/release-notes.md"
  python3 - "$VERSION" "$TAG" "$REPO" > "$NOTES_FILE" <<'PY'
import re
import sys

version, tag, repo = sys.argv[1], sys.argv[2], sys.argv[3]
try:
    with open("CHANGELOG.md", encoding="utf-8") as f:
        text = f.read()
except OSError:
    text = ""
match = re.search(
    rf"(?ms)^##\s+{re.escape(version)}(?:\s+[—–-].*?)?\s*$(.*?)(?=^##\s|\Z)",
    text,
)
body = match.group(1).strip() if match else ""
if body:
    print(f"## HackerOne {version}\n\n{body}")
else:
    print(
        f"## HackerOne {version}\n\n"
        f"Release notes: https://github.com/{repo}/releases/tag/{tag}\n\n"
        "Verify downloads with `SHA256SUMS.txt`."
    )
PY
  log "Using generated release notes from CHANGELOG.md / default template"
else
  log "Using release notes file: $NOTES_FILE"
fi

log "Version: $VERSION (versionCode $VERSION_CODE)"
log "Tag: $TAG"
log "Android SDK: $ANDROID_HOME"
log "Android NDK: $NDK_DIR"
log "Java: $(command -v javac)"
log "apksigner: $APKSIGNER"
log "zipalign: $ZIPALIGN"
log "ELF reader: $ELF_READER"

ARM64_APK="$ROOT_DIR/target/android/h1-mobile/h1-mobile-arm64-v8a.apk"
X86_64_APK="$ROOT_DIR/target/android/h1-mobile/h1-mobile-x86_64.apk"
DESKTOP_BIN="$ROOT_DIR/target/release/h1-mobile"
STAGE_DIR="$ROOT_DIR/target/release-assets/$TAG"
ASSET_ARM64="h1-mobile-${VERSION}-arm64-v8a.apk"
ASSET_X86_64="h1-mobile-${VERSION}-x86_64.apk"
ASSET_LINUX="h1-mobile-${VERSION}-linux-x86_64"
ASSET_SUMS="SHA256SUMS.txt"

verify_apk() {
  local apk="$1"
  local abi="$2"
  local sig_out align_out so_entry so_file method load_aligns align value count

  [[ -f "$apk" ]] || die "APK not found: $apk"

  log "Verifying APK signature: $(basename "$apk")"
  if ! sig_out="$("$APKSIGNER" verify --print-certs "$apk" 2>&1)"; then
    printf '%s\n' "$sig_out" >&2
    die "apksigner verification failed for $apk"
  fi
  printf '%s\n' "$sig_out" | sed 's/^/[release]   /'
  if printf '%s\n' "$sig_out" | grep -q 'CN=Rune Debug'; then
    warn "$(basename "$apk") is debug-signed (Rune Debug); set RUNE_ANDROID_KEYSTORE for production signing"
  fi

  log "Verifying zipalign -c -P 16 4: $(basename "$apk")"
  if ! align_out="$("$ZIPALIGN" -c -P 16 4 "$apk" 2>&1)"; then
    printf '%s\n' "$align_out" >&2
    die "zipalign verification failed for $apk"
  fi
  if [[ -n "$align_out" ]]; then
    printf '%s\n' "$align_out" | sed 's/^/[release]   /'
  fi

  log "Verifying ELF LOAD alignment (2**14) in lib/${abi}/*.so"
  so_entry="$(unzip -Z1 "$apk" | awk -v abi="$abi" '$0 ~ "^lib/" abi "/[^/]+\\.so$" { print; exit }')"
  [[ -n "$so_entry" ]] || die "No native library found under lib/${abi}/ in $apk"

  method="$(unzip -lv "$apk" "$so_entry" | awk '$1 ~ /^[0-9]+$/ && $2 ~ /^(Stored|Defl)/ { print $2; exit }')"
  if [[ -n "$method" && "$method" != "Stored" ]]; then
    die "Native library $so_entry is compressed ($method); it must be stored uncompressed for 16 KB page-size support"
  fi

  so_file="$TMP_DIR/$(basename "$so_entry")"
  unzip -p "$apk" "$so_entry" > "$so_file"
  [[ -s "$so_file" ]] || die "Failed to extract $so_entry from $apk"

  load_aligns="$("$ELF_READER" -lW "$so_file" | awk '$1 == "LOAD" { print $NF }')"
  [[ -n "$load_aligns" ]] || die "No ELF LOAD segments found in $so_entry"

  count=0
  while IFS= read -r align; do
    [[ -n "$align" ]] || continue
    if [[ "$align" =~ ^0x[0-9a-fA-F]+$ ]]; then
      value=$((align))
    elif [[ "$align" =~ ^2\*\*([0-9]+)$ ]]; then
      value=$((1 << BASH_REMATCH[1]))
    else
      die "Unrecognized ELF LOAD alignment '$align' in $so_entry"
    fi
    if (( value < 16384 )); then
      die "ELF LOAD alignment $align is below 2**14 (0x4000) in $so_entry"
    fi
    count=$((count + 1))
  done <<< "$load_aligns"
  (( count > 0 )) || die "No ELF LOAD segments found in $so_entry"
  log "ELF LOAD alignment OK in $so_entry: $(printf '%s' "$load_aligns" | tr '\n' ' ')"
}

step "Building release artifacts"
if [[ "$DRY_RUN" -eq 1 ]]; then
  log "[dry-run] would run: rune android build --release --abi arm64-v8a --minify --strip symbols"
  log "[dry-run] would run: rune android build --release --abi x86_64 --minify --strip symbols"
  log "[dry-run] would run: cargo build --release --locked"
else
  log "Building Android arm64-v8a release APK"
  rune android build --release --abi arm64-v8a --minify --strip symbols
  log "Building Android x86_64 release APK"
  rune android build --release --abi x86_64 --minify --strip symbols
  log "Building Linux desktop release binary"
  cargo build --release --locked
  [[ -f "$ARM64_APK" ]] || die "Expected APK not found: $ARM64_APK"
  [[ -f "$X86_64_APK" ]] || die "Expected APK not found: $X86_64_APK"
  [[ -x "$DESKTOP_BIN" ]] || die "Expected desktop binary not found or not executable: $DESKTOP_BIN"
fi

step "Verifying release artifacts"
if [[ "$DRY_RUN" -eq 1 ]]; then
  log "[dry-run] would verify APK signatures with: $APKSIGNER verify --print-certs <apk>"
  log "[dry-run] would verify ZIP alignment with: $ZIPALIGN -c -P 16 4 <apk>"
  log "[dry-run] would verify ELF LOAD alignment >= 2**14 (0x4000) for lib/arm64-v8a/*.so and lib/x86_64/*.so"
  log "[dry-run] would verify the desktop binary is an x86-64 ELF executable"
else
  verify_apk "$ARM64_APK" "arm64-v8a"
  verify_apk "$X86_64_APK" "x86_64"
  if command -v file >/dev/null 2>&1; then
    file "$DESKTOP_BIN" | grep -q 'ELF 64-bit LSB.*x86-64' || die "Desktop binary is not an x86-64 ELF: $(file "$DESKTOP_BIN")"
  fi
  log "Desktop binary OK: $DESKTOP_BIN"
fi

step "Staging release assets"
if [[ "$DRY_RUN" -eq 1 ]]; then
  log "[dry-run] would stage in $STAGE_DIR:"
  log "[dry-run]   $ASSET_ARM64"
  log "[dry-run]   $ASSET_X86_64"
  log "[dry-run]   $ASSET_LINUX"
  log "[dry-run]   $ASSET_SUMS"
  SHA_ARM64="<sha256>"
  SHA_X86_64="<sha256>"
  SHA_LINUX="<sha256>"
else
  rm -rf -- "$STAGE_DIR"
  mkdir -p -- "$STAGE_DIR"
  cp -- "$ARM64_APK" "$STAGE_DIR/$ASSET_ARM64"
  cp -- "$X86_64_APK" "$STAGE_DIR/$ASSET_X86_64"
  cp -- "$DESKTOP_BIN" "$STAGE_DIR/$ASSET_LINUX"
  chmod +x "$STAGE_DIR/$ASSET_LINUX"
  (
    cd -- "$STAGE_DIR"
    sha256sum "$ASSET_ARM64" "$ASSET_X86_64" "$ASSET_LINUX" > "$ASSET_SUMS"
    sha256sum -c "$ASSET_SUMS"
  )
  SHA_ARM64="$(awk -v f="$ASSET_ARM64" '$2 == f { print $1 }' "$STAGE_DIR/$ASSET_SUMS")"
  SHA_X86_64="$(awk -v f="$ASSET_X86_64" '$2 == f { print $1 }' "$STAGE_DIR/$ASSET_SUMS")"
  SHA_LINUX="$(awk -v f="$ASSET_LINUX" '$2 == f { print $1 }' "$STAGE_DIR/$ASSET_SUMS")"
  [[ -n "$SHA_ARM64" && -n "$SHA_X86_64" && -n "$SHA_LINUX" ]] || die "Failed to read checksums from $STAGE_DIR/$ASSET_SUMS"
  log "Staged assets in $STAGE_DIR"
fi

step "Publishing GitHub release $TAG"
if [[ "$DRY_RUN" -eq 1 ]]; then
  log "[dry-run] would check: gh release view $TAG --repo $GH_REPO"
  log "[dry-run] if missing: gh release create $TAG --repo $GH_REPO --title 'HackerOne $VERSION' --target $HEAD_SHA --notes-file $NOTES_FILE <assets>"
  log "[dry-run] if present: gh release upload $TAG --repo $GH_REPO --clobber <assets> && gh release edit $TAG --repo $GH_REPO --notes-file $NOTES_FILE"
  RELEASE_URL="https://github.com/${REPO}/releases/tag/${TAG}"
  PUBLISHED_AT="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  ASSET_URL_ARM64="https://github.com/${REPO}/releases/download/${TAG}/${ASSET_ARM64}"
  ASSET_URL_X86_64="https://github.com/${REPO}/releases/download/${TAG}/${ASSET_X86_64}"
  ASSET_URL_LINUX="https://github.com/${REPO}/releases/download/${TAG}/${ASSET_LINUX}"
else
  if gh release view "$TAG" --repo "$GH_REPO" >/dev/null 2>&1; then
    log "Release $TAG already exists; uploading assets with --clobber"
    gh release upload "$TAG" --repo "$GH_REPO" --clobber \
      "$STAGE_DIR/$ASSET_ARM64" "$STAGE_DIR/$ASSET_X86_64" "$STAGE_DIR/$ASSET_LINUX" "$STAGE_DIR/$ASSET_SUMS"
    gh release edit "$TAG" --repo "$GH_REPO" --notes-file "$NOTES_FILE"
  else
    REMOTE_TAG_SHA="$(git ls-remote --tags origin "refs/tags/$TAG" "refs/tags/$TAG^{}" 2>/dev/null | awk '{print $1}' | tail -n 1 || true)"
    if [[ -n "$REMOTE_TAG_SHA" && "$REMOTE_TAG_SHA" != "$HEAD_SHA" ]]; then
      die "Remote tag $TAG already exists at $REMOTE_TAG_SHA, not HEAD ($HEAD_SHA); refusing to publish a mismatched release"
    fi
    CREATE_ARGS=(release create "$TAG" --repo "$GH_REPO" --title "HackerOne ${VERSION}" --notes-file "$NOTES_FILE")
    if [[ -z "$REMOTE_TAG_SHA" ]]; then
      CREATE_ARGS+=(--target "$HEAD_SHA")
    fi
    CREATE_ARGS+=("$STAGE_DIR/$ASSET_ARM64" "$STAGE_DIR/$ASSET_X86_64" "$STAGE_DIR/$ASSET_LINUX" "$STAGE_DIR/$ASSET_SUMS")
    log "Creating release $TAG"
    gh "${CREATE_ARGS[@]}"
  fi
  RELEASE_JSON="$(gh release view "$TAG" --repo "$GH_REPO" --json url,publishedAt,assets)"
  PUBLISHED_AT="$(printf '%s' "$RELEASE_JSON" | python3 -c 'import json, sys; print(json.load(sys.stdin).get("publishedAt") or "")')"
  if [[ -z "$PUBLISHED_AT" ]]; then
    PUBLISHED_AT="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  fi
  for asset in "$ASSET_ARM64" "$ASSET_X86_64" "$ASSET_LINUX" "$ASSET_SUMS"; do
    printf '%s' "$RELEASE_JSON" | python3 -c 'import json, sys; names = {a["name"] for a in json.load(sys.stdin)["assets"]}; sys.exit(0 if sys.argv[1] in names else 1)' "$asset" \
      || die "Release $TAG is missing uploaded asset: $asset"
  done
  RELEASE_URL="https://github.com/${REPO}/releases/tag/${TAG}"
  ASSET_URL_ARM64="https://github.com/${REPO}/releases/download/${TAG}/${ASSET_ARM64}"
  ASSET_URL_X86_64="https://github.com/${REPO}/releases/download/${TAG}/${ASSET_X86_64}"
  ASSET_URL_LINUX="https://github.com/${REPO}/releases/download/${TAG}/${ASSET_LINUX}"
  log "Release published: $RELEASE_URL"
fi

step "Updating site/latest.json"
LATEST_JSON="$ROOT_DIR/site/latest.json"
if [[ ! -f "$LATEST_JSON" ]]; then
  log "site/latest.json not found; skipping website metadata update"
else
  if [[ "$DRY_RUN" -eq 1 ]]; then
    log "[dry-run] would update $LATEST_JSON (preview below; no file written)"
  else
    log "Updating $LATEST_JSON"
  fi
  python3 - "$LATEST_JSON" "$VERSION" "$VERSION_CODE" "$PUBLISHED_AT" "$RELEASE_URL" "$NOTES_FILE" \
    "$ASSET_URL_ARM64" "$ASSET_URL_X86_64" "$ASSET_URL_LINUX" \
    "$SHA_ARM64" "$SHA_X86_64" "$SHA_LINUX" \
    "$ASSET_ARM64" "$ASSET_X86_64" "$ASSET_LINUX" "$DRY_RUN" <<'PY'
import json
import os
import sys

(
    path,
    version,
    version_code,
    published_at,
    release_url,
    notes_file,
    url_arm64,
    url_x86_64,
    url_linux,
    sha_arm64,
    sha_x86_64,
    sha_linux,
    asset_arm64,
    asset_x86_64,
    asset_linux,
    dry_run,
) = sys.argv[1:17]

with open(path, encoding="utf-8") as f:
    data = json.load(f)

with open(notes_file, encoding="utf-8") as f:
    notes = f.read().strip()

assets = {
    "android_arm64": {"url": url_arm64, "sha256": sha_arm64, "filename": asset_arm64},
    "android_x86_64": {"url": url_x86_64, "sha256": sha_x86_64, "filename": asset_x86_64},
    "linux_x86_64": {"url": url_linux, "sha256": sha_linux, "filename": asset_linux},
}


def classify(text):
    t = str(text).lower()
    if "arm64" in t or "aarch64" in t:
        return "android_arm64"
    if "linux" in t or "desktop" in t:
        return "linux_x86_64"
    if "x86_64" in t or "x86-64" in t or "x86" in t or "emulator" in t:
        return "android_x86_64"
    return None


def update_url_value(value, asset):
    if isinstance(value, str):
        return asset["url"]
    if isinstance(value, dict):
        for key in ("url", "download_url", "downloadUrl", "href", "link"):
            if key in value:
                value[key] = asset["url"]
                break
        else:
            value["url"] = asset["url"]
        for key in ("sha256", "checksum", "hash"):
            if key in value:
                value[key] = asset["sha256"]
        for key in ("filename", "file", "asset"):
            if key in value and isinstance(value[key], str) and "h1-mobile-" in value[key]:
                value[key] = asset["filename"]
        return value
    return value


def update_url_map(mapping):
    matched = set()
    for key in list(mapping.keys()):
        target = classify(key)
        if target:
            mapping[key] = update_url_value(mapping[key], assets[target])
            matched.add(target)
    for target, asset in assets.items():
        if target not in matched:
            mapping[target] = asset["url"]
    return mapping


def update_sha_map(mapping):
    matched = set()
    for key in list(mapping.keys()):
        target = classify(key)
        if target:
            mapping[key] = assets[target]["sha256"]
            matched.add(target)
    for target, asset in assets.items():
        if target not in matched:
            mapping[target] = asset["sha256"]
    return mapping


def update_url_list(items):
    matched = set()
    for item in items:
        if not isinstance(item, dict):
            continue
        haystack = " ".join(
            str(item.get(k, ""))
            for k in ("id", "abi", "key", "name", "label", "platform", "title", "file", "filename", "url")
        )
        target = classify(haystack)
        if target:
            update_url_value(item, assets[target])
            matched.add(target)
    for target, asset in assets.items():
        if target not in matched:
            items.append({"name": target, "url": asset["url"], "sha256": asset["sha256"]})
    return items


data["version"] = version
data["version_code"] = int(version_code)

existing_published = data.get("published_at")
if (
    isinstance(existing_published, str)
    and len(existing_published) == 10
    and existing_published[4] == "-"
    and existing_published[7] == "-"
):
    data["published_at"] = published_at[:10]
else:
    data["published_at"] = published_at

data["release_url"] = release_url
data["notes"] = notes

downloads = data.get("downloads")
if isinstance(downloads, dict):
    data["downloads"] = update_url_map(downloads)
elif isinstance(downloads, list):
    data["downloads"] = update_url_list(downloads)
else:
    data["downloads"] = {key: asset["url"] for key, asset in assets.items()}

sha = data.get("sha256")
if isinstance(sha, dict):
    data["sha256"] = update_sha_map(sha)
else:
    data["sha256"] = {key: asset["sha256"] for key, asset in assets.items()}

output = json.dumps(data, indent=2, ensure_ascii=False) + "\n"
if dry_run == "1":
    sys.stdout.write(output)
else:
    tmp_path = path + ".tmp"
    with open(tmp_path, "w", encoding="utf-8") as f:
        f.write(output)
    os.chmod(tmp_path, os.stat(path).st_mode)
    os.replace(tmp_path, path)
PY
  if [[ "$DRY_RUN" -eq 1 ]]; then
    log "[dry-run] site/latest.json preview shown above; no file written"
  else
    log "Updated $LATEST_JSON"
  fi
fi

step "Next steps"
if [[ -f "$LATEST_JSON" ]]; then
  log "Review and commit site/latest.json, then push:"
  log "  git add site/latest.json && git commit -m \"Update site metadata for ${TAG}\" && git push"
fi
log "Deploy the website when ready (not run automatically):"
log "  cd site && vercel --prod"
if [[ ! -f "$LATEST_JSON" ]]; then
  log "Release published: $RELEASE_URL"
fi
