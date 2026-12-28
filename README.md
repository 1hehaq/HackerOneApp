# HackerOne

A fast, focused, independent HackerOne client for Android and desktop, built with [Rune](https://github.com/anomalyco/rune).

This app is **unofficial and not affiliated with, endorsed by, or sponsored by HackerOne**. It uses your own HackerOne API token and talks directly to `api.hackerone.com`; there is no developer backend.

## Launch video

[![Watch the Dither Void launch video](docs/launch-poster.png)](https://hackerone-app.vercel.app/#launch)

[Watch the 18-second launch video on the website](https://hackerone-app.vercel.app/#launch) · [Download the MP4](docs/launch.mp4)

![HackerOne home screen](docs/screenshots/home-dark.png)

## What it does

- **Inbox first** — needs-action, open, and resolved reports with search, sorting, severity, state, and bounty context.
- **Report timelines** — summary, structured scope, weakness, bounties, duplicate links, activity, and attachments.
- **Program intelligence** — overview, structured scope and exclusions, bounty table, policy versions, updates, weaknesses, and custom fields.
- **Local notifications** — polls while the app is open, deduplicates notifications, respects HackerOne content tiers, tracks unread state, and posts on-device notifications with the white H1 mark. On Android, a background JobScheduler check runs about every 15 minutes and can notify while the app is closed.
- **Hacktivity** — in-app disclosed-report feed with filters, search, and sorting; opens disclosures inside the app instead of the browser.
- **Account** — profile stats, earnings, payouts, invitations, hacktivity, and report intents.
- **Onboarding** — Get started, connect with your HackerOne username and API token, then review permissions for notifications, app lock, and screen-capture blocking before entering the app.
- **Privacy** — API token in the OS credential store, fail-closed encrypted local cache, app-switcher privacy cover, optional device lock, and Android screen-capture blocking.
- **Dither Void design system** — black void, native WGSL halftone dither, 8px geometry everywhere, minimal brief copy, Unbounded/Onest/Martian Mono with an App/System font setting, dark default plus light and system themes, stronger borders and shadows, native pull-to-refresh, and Lucide icons only where functional.

## Screenshots

| Onboarding | Connect |
| --- | --- |
| ![Onboarding](docs/screenshots/onboarding-dark.png) | ![Connect](docs/screenshots/connect-dark.png) |

| Dark | Light |
| --- | --- |
| ![Home dark](docs/screenshots/home-dark.png) | ![Home light](docs/screenshots/home-light.png) |
| ![Inbox](docs/screenshots/inbox-dark.png) | ![Report](docs/screenshots/report-dark.png) |
| ![Program](docs/screenshots/program-dark.png) | ![About](docs/screenshots/about-dark.png) |
| ![Hacktivity](docs/screenshots/hacktivity-dark.png) | ![Notifications](docs/screenshots/notifications-dark.png) |
| ![Profile](docs/screenshots/profile-dark.png) | ![Programs](docs/screenshots/programs-dark.png) |
| ![Settings](docs/screenshots/settings-dark.png) | |

## Status and scope

This app is a **read-first companion**. It does not submit reports, post comments, or change report state. Report intents and invitations are shown read-only; continue those actions on HackerOne.

Notifications are **local only**. HackerOne does not provide remote push for personal API tokens. On Android, the app schedules a background check about every 15 minutes with JobScheduler and can post local notifications while the app is closed; on desktop it polls while the app is open. Background checks are best-effort and depend on Android battery and network scheduling.

Attachments open in your browser. The app does not embed a browser.

## Requirements

- Rust (edition 2024) and Cargo
- Rune CLI (`rune`) for Android builds and `rune check`
- For Android: Android SDK, Android NDK, JDK 21 (`javac`), `kotlinc`, and Rust Android targets:
  ```sh
  rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
  ```
- For iOS: macOS with Xcode. iOS cannot be built on Linux.

Rune is pinned to a specific git revision in `Cargo.toml` and `Cargo.lock`:

```toml
rune = { git = "https://github.com/anomalyco/rune.git", rev = "ed58a17dbd7bb6e7e6dfa2150b431f3f9a8ea526" }
rune-notify = { git = "https://github.com/anomalyco/rune.git", rev = "ed58a17dbd7bb6e7e6dfa2150b431f3f9a8ea526" }
```

## Connect

1. Sign in to HackerOne and open **Settings → API Token**.
2. Create a new token and copy it immediately — HackerOne shows it once. Creating a new token revokes the previous one.
3. Open HackerOne, choose **Connect API token**, enter your HackerOne username and paste the token.
4. The token is stored in the operating system credential store and never written to preferences, logs, or the repository.


## Build and run

### Desktop

```sh
cargo run
```

Headless preview and snapshots:

```sh
cargo run -- --snap preview.png --size 390x844 --settle
```

Use isolated directories when taking snapshots so they do not touch your real app data:

```sh
RUNE_DIRS_ROOT=/tmp/hackerone-dirs RUNE_CREDENTIALS=/tmp/hackerone-creds \
  cargo run -- --snap preview.png --size 390x844 --settle
```

### Android

Set the Android toolchain environment:

```sh
export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_NDK_LATEST_HOME="$ANDROID_HOME/ndk/27.0.12077973"
export JAVA_HOME=/usr/lib/jvm/java-21-openjdk
export PATH="$JAVA_HOME/bin:$PATH"
```

Build a debug APK:

```sh
rune android build --abi arm64-v8a
```

Build a smaller release APK (recommended for sharing):

```sh
rune android build --release --abi arm64-v8a --minify --strip symbols
```

`--compact` is intentionally not used: it compresses native libraries and conflicts with the manifest's `android:extractNativeLibs="false"` setting that keeps the 16 KB-aligned `.so` uncompressed.

For an emulator, build the matching ABI:

```sh
rune android build --abi x86_64
```

The APK is written under `target/android/h1-mobile/`. Install it with `adb install -r <apk>` or `rune android run`.

#### Release signing

`rune android build --release` uses Rune's debug keystore unless you provide a release keystore. Supply one through Rune's CLI flags or `RUNE_ANDROID_*` environment variables; never commit a keystore or its passwords. Example:

```sh
rune android build --release --abi arm64-v8a --minify --strip symbols \
  --keystore /path/to/release.keystore \
  --store-pass "$KEYSTORE_PASSWORD" \
  --key-alias "$KEY_ALIAS" \
  --key-pass "$KEY_PASSWORD"
```

Verify the signer and checksum before sharing:

```sh
apksigner verify --print-certs target/android/h1-mobile/h1-mobile-arm64-v8a.apk
sha256sum target/android/h1-mobile/h1-mobile-arm64-v8a.apk
```

#### 16 KB page-size alignment

`.cargo/config.toml` links Android targets with `max-page-size=16384` and `common-page-size=16384`, and the manifest sets `android:extractNativeLibs="false"`. Rune stores the native library uncompressed and zipaligns with `-P 16`. Verify both ELF and ZIP alignment:

```sh
unzip -p target/android/h1-mobile/h1-mobile-arm64-v8a.apk lib/arm64-v8a/libh1_mobile.so > /tmp/libh1_mobile.so
llvm-objdump -p /tmp/libh1_mobile.so | grep LOAD   # expect align 2**14
zipalign -c -P 16 4 target/android/h1-mobile/h1-mobile-arm64-v8a.apk
```

Android resources in `res/` provide the adaptive Dither Void H1 launcher icon: the white H1 mark over a faded halftone dither. The manifest declares `INTERNET`, `ACCESS_NETWORK_STATE`, `POST_NOTIFICATIONS`, `USE_BIOMETRIC`, `VIBRATE`, and `RECEIVE_BOOT_COMPLETED`, disables backups and cleartext traffic, and registers the `researcher://` deep-link scheme. `android/src/main/java/dev/researcher/app/` contains the host `Application` lifecycle hook and the background notification JobService.

### iOS

Rune supports iOS, but this project has not been built for iOS on Linux. Use a macOS machine with Xcode and follow Rune's iOS documentation. iOS screen-capture exclusion is not supported by Rune; the app-switcher privacy cover still applies. App lock uses Rune's user-presence API, which is Android-only in the pinned Rune revision; desktop and iOS show it as unavailable.

## Download and updates

- **Website:** [hackerone-app.vercel.app](https://hackerone-app.vercel.app) — downloads, release notes, and checksums.
- **GitHub Releases:** [1hehaq/h1app releases](https://github.com/1hehaq/h1app/releases) — versioned Android APKs (`arm64-v8a`, `x86_64`), the Linux `x86_64` desktop binary, and `SHA256SUMS.txt`.

The app checks the website's [`latest.json`](https://hackerone-app.vercel.app/latest.json) for a newer version on launch and from **Settings → About**. When a newer version is available, the update prompt shows the release notes and opens the matching download or the GitHub release page in your browser. The check is read-only, sends no account data, and never installs updates silently.

### Release pipeline

Maintainers publish a release from a clean checkout after bumping the version in `Cargo.toml`, `Cargo.lock`, and `AndroidManifest.xml`:

```sh
scripts/release.sh 1.3.1 [path/to/notes.md]
```

The script verifies the clean tree and matching versions, builds the `arm64-v8a` and `x86_64` Android release APKs plus the Linux desktop binary, verifies APK signatures with `apksigner`, `zipalign -c -P 16 4`, and ELF `LOAD` alignment of `2**14`, stages versioned assets with `SHA256SUMS.txt`, creates or updates the GitHub release `v<version>` using the notes file, and updates `site/latest.json` when present. Release signing uses Rune's `RUNE_ANDROID_KEYSTORE` / `RUNE_ANDROID_*` environment variables; the script never stores secrets. It never deploys the website automatically: review and commit `site/latest.json`, then run the printed Vercel command. Use `scripts/release.sh --dry-run <version>` to validate inputs and print the plan without building, uploading, or modifying files.

## Deep links

HackerOne accepts links in these forms:

- `researcher://report/<id>`
- `researcher://program/<handle>`
- `researcher://inbox`, `researcher://notifications`, `researcher://search`
- `researcher://earnings`, `researcher://profile`, `researcher://settings`
- `researcher://invitations`, `researcher://hacktivity`, `researcher://intents`, `researcher://about`

Links received before connecting or while the app is locked are held and applied after a successful connection or unlock.

## Privacy and security

- **Token storage:** `rune::credentials` (Android Keystore-backed credential store; platform keychain on desktop/iOS). Never stored in `rune::prefs`.
- **Cache:** encrypted at rest with ChaCha20-Poly1305 using a random 256-bit key kept in the credential store. The cache **fails closed**: if the key is unavailable, nothing is written and no plaintext fallback exists. Cache files are written atomically with `0600` permissions on Unix.
- **No backend:** requests go directly to `https://api.hackerone.com` with HTTP Basic auth and `Accept: application/json`. The client validates the exact HTTPS origin before sending credentials, including pagination links.
- **No analytics or telemetry:** no third-party SDKs, no tracking, no AI processing of report content.
- **App lock:** optional device authentication via `Tx::request_user_presence`; privacy cover hides content when the app is backgrounded. Cold start with app lock enabled requires authentication before content is shown. Rune v1 user presence is Android-only; desktop/iOS show app lock as unavailable.
- **Capture blocking:** `exclude_from_capture` is enabled by default, applied from saved settings at boot, and can be toggled in Settings; Android honors it, iOS does not.
- **Attachments:** risky file types (HTML, SVG, JavaScript, executables, scripts, PDFs, macro-enabled documents, and more) show a warning before opening in the browser. Pre-signed attachment URLs expire after about an hour; opening an older link refreshes the report first.
- **Account switching:** connecting and disconnecting clear account-scoped data, cancel in-flight sync results, and erase the local cache on disconnect.

## API behaviour

- Base URL: `https://api.hackerone.com`
- Auth: HTTP Basic (`username:token`)
- Accepts JSON:API responses and normalizes them into domain models in `src/models.rs`.
- Handles `400`, `401`, `403`, `404`, `406`, `408`, `409`, `422`, `429` (with `Retry-After`), `5xx`, network, and decode errors with actionable messages.
- Retries once on `409`, `500`, `502`, `503`, and `504`; overall request timeout is 30 seconds.
- Paginates list endpoints and caps pages to keep mobile requests bounded. Reports use explicit `page[number]` requests with ID de-duplication so accounts with more than 50 reports load past the first page even when the API omits `links.next`.
- Polls every 15–300 seconds (default 30) while the app is open; configurable in Settings.
- On Android, a persisted JobScheduler job checks notifications about every 15 minutes while the app is closed; it reads the token from the OS credential store and posts local notifications for new unread items.
- Notification content follows HackerOne's content tier (`full`, `minimal`, `none`).
- Hacktivity requests `queryString=disclosed:true` and filters to disclosed items.
- Invitations fetch open program and pentest invitations.
- Program extras (scope, rewards, policy, updates, weaknesses, custom fields) load independently and show a retryable error if any sub-fetch fails.

## Project layout

```text
src/
  api.rs          HackerOne API client, auth, pagination, error mapping
  app.rs          Rune App lifecycle, hooks, notification click routing
  dither.rs       Native WGSL halftone dither shader
  icons.rs        Generated Lucide icon subset
  models.rs       Domain models, JSON:API parsers, formatting helpers
  state.rs        App state, navigation, sync, notifications, deep links, privacy
  storage.rs      Credential store, encrypted cache, preferences
  theme.rs        Futurist design tokens (Unbounded / Onest / Martian Mono)
  view.rs         Root view and screen dispatch
  ui/             Shared primitives, markdown renderer, tab bar
  screens/        Onboarding, connect, home, inbox, report, notifications,
                  programs, program, account, discover, sheets, overlays
assets/
  fonts/          Unbounded, Onest, Martian Mono + OFL license texts
  icons/          Lucide SVGs + ISC license
  licenses/       Rune MIT license text
android/          Android host sources (H1App, BackgroundSyncJob)
res/              Android adaptive launcher icon
docs/logo.png     Dither Void H1 mark logo
docs/launch.mp4   Dither Void launch video
docs/launch-poster.png  Launch video poster
docs/screenshots/ README screenshots
```

## Verify

```sh
rune check
cargo test
cargo run -- --snap preview.png --size 390x844 --settle
```

The unit tests cover base64 RFC 4648 vectors and malformed input, URL encoding, API host allowlist, API error detail parsing, rate-limit guidance, JSON:API report/payout/hacktivity/notification parsing, attachment risk detection, money/timestamp formatting, and encrypted cache round-trips, nonce uniqueness, tamper/truncation rejection, and plaintext rejection.

## Known limitations

- Read-only: no report submission, comments, or state changes.
- Local notifications only; no remote push.
- Background notification checks run on Android only (about every 15 minutes, best-effort); desktop polls while the app is open.
- The HackerOne notifications endpoint can occasionally return server errors; failures are isolated and retried on the next poll or background check.
- Attachments open in the system browser.
- App lock is Android-only in the pinned Rune revision; desktop/iOS show it as unavailable.
- iOS build and iOS biometrics/capture exclusion are not verified here.
- HackerOne API behaviour was verified against the public API documentation and synthetic fixtures; live behaviour depends on your token and account permissions.
- Release APKs built without a maintainer keystore are debug-signed; sign with your own keystore before distributing.
- Release artifacts are published on GitHub Releases; the source tree includes a lightweight CI workflow for `cargo check --locked` and `cargo test --locked`.

## Release status and legal

This app is an independent, unofficial project. It is **not affiliated with, endorsed by, or sponsored by HackerOne**. HackerOne and the H1 mark are trademarks of HackerOne, used here for identification only.

HackerOne's terms and program policies govern your use of the HackerOne API and report data. Public distribution, app-store listing, or commercial use of a third-party HackerOne client may require written permission from HackerOne. This repository does **not** claim that permission, and nothing here is legal advice. Before publishing binaries or listing the app, review HackerOne's current terms and obtain any permission you need. You are responsible for complying with HackerOne's terms and each program's policy.

## License

MIT. See [LICENSE](LICENSE).

Bundled third-party assets and notices:

- **Rune Framework** — MIT, Copyright (c) 2026 Anomaly (`assets/licenses/RUNE-LICENSE.txt`)
- **Lucide icons** — ISC, Copyright (c) 2026 Lucide Icons and Contributors (`assets/icons/LICENSE-LUCIDE.txt`)
- **Unbounded, Onest, Martian Mono** — SIL Open Font License 1.1 (`assets/fonts/OFL-*.txt`)

See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for the full notices. The license texts are kept in the repository under `assets/`.

## Disclaimer

This app is an independent, unofficial project. It is not affiliated with, endorsed by, or sponsored by HackerOne. HackerOne and the H1 mark are trademarks of HackerOne, used here for identification only. You use your own API token and are responsible for complying with HackerOne's terms and each program's policy.
