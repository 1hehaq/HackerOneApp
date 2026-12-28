//! In-app update checker: fetches the public release manifest and compares versions.

use std::collections::BTreeMap;
use std::io::Read;
use std::time::Duration;

use serde::Deserialize;
use url::Url;

pub const UPDATE_MANIFEST_URL: &str = "https://hackerone-app.vercel.app/latest.json";
pub const UPDATE_MANIFEST_HOST: &str = "hackerone-app.vercel.app";
pub const RELEASES_URL: &str = "https://github.com/1hehaq/h1app/releases";

const USER_AGENT: &str = concat!(
    "HackerOne/",
    env!("CARGO_PKG_VERSION"),
    " (independent unofficial client)"
);
const MAX_MANIFEST_BYTES: u64 = 256 * 1024;

pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl SemVer {
    pub fn parse(input: &str) -> Option<Self> {
        let s = input.trim();
        let s = s.strip_prefix('v').or_else(|| s.strip_prefix('V')).unwrap_or(s);
        let (without_build, build) = match s.split_once('+') {
            Some((core, build)) => (core, Some(build)),
            None => (s, None),
        };
        if let Some(build) = build {
            if !valid_identifiers(build) {
                return None;
            }
        }
        let (core, pre) = match without_build.split_once('-') {
            Some((core, pre)) => (core, Some(pre)),
            None => (without_build, None),
        };
        if let Some(pre) = pre {
            if !valid_identifiers(pre) {
                return None;
            }
        }
        let mut parts = core.split('.');
        let major = parse_part(parts.next()?)?;
        let minor = parse_part(parts.next()?)?;
        let patch = parse_part(parts.next()?)?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self { major, minor, patch })
    }
}

impl std::fmt::Display for SemVer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

fn parse_part(part: &str) -> Option<u64> {
    if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if part.len() > 1 && part.starts_with('0') {
        return None;
    }
    part.parse::<u64>().ok()
}

fn valid_identifiers(s: &str) -> bool {
    !s.is_empty()
        && s.split('.').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateInfo {
    pub version: String,
    pub version_code: u64,
    pub published_at: Option<String>,
    pub release_url: String,
    pub notes: String,
    pub downloads: BTreeMap<String, String>,
    pub sha256: BTreeMap<String, String>,
}

impl UpdateInfo {
    pub fn is_newer_than(&self, current: &str) -> bool {
        match (SemVer::parse(&self.version), SemVer::parse(current)) {
            (Some(new), Some(cur)) => new > cur,
            _ => false,
        }
    }

    pub fn download_url_for(&self, os: &str, arch: &str) -> Option<&str> {
        let key = platform_key(os, arch)?;
        self.downloads
            .get(key)
            .map(String::as_str)
            .filter(|url| is_safe_external_url(url))
    }

    pub fn download_url(&self) -> Option<&str> {
        self.download_url_for(std::env::consts::OS, std::env::consts::ARCH)
    }

    pub fn target_url(&self) -> String {
        if let Some(url) = self.download_url() {
            return url.to_string();
        }
        if is_safe_external_url(&self.release_url) {
            return self.release_url.clone();
        }
        RELEASES_URL.to_string()
    }
}

pub fn platform_key(os: &str, arch: &str) -> Option<&'static str> {
    match (os, arch) {
        ("android", "aarch64" | "arm64") => Some("android_arm64"),
        ("android", "x86_64") => Some("android_x86_64"),
        ("linux", "x86_64") => Some("linux_x86_64"),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateError {
    InvalidUrl,
    Network(String),
    Http(u16),
    Decode(String),
    Internal(String),
}

impl UpdateError {
    pub fn user_message(&self) -> &'static str {
        match self {
            Self::InvalidUrl => "invalid update URL",
            Self::Network(_) => "check your connection",
            Self::Http(_) => "update server unavailable",
            Self::Decode(_) => "unexpected update response",
            Self::Internal(_) => "try again",
        }
    }
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidUrl => write!(f, "Refusing to request an unexpected update URL"),
            Self::Network(msg) => write!(f, "Network error: {msg}"),
            Self::Http(code) => write!(f, "Update server returned HTTP {code}"),
            Self::Decode(msg) => write!(f, "Invalid update manifest: {msg}"),
            Self::Internal(msg) => write!(f, "Update check failed: {msg}"),
        }
    }
}

impl std::error::Error for UpdateError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Available(UpdateInfo),
    Failed(UpdateError),
}

impl Default for UpdateStatus {
    fn default() -> Self {
        Self::Idle
    }
}

impl UpdateStatus {
    pub fn available(&self) -> Option<&UpdateInfo> {
        match self {
            Self::Available(info) => Some(info),
            _ => None,
        }
    }
}

pub fn is_allowed_manifest_url(url: &str) -> bool {
    let Ok(u) = Url::parse(url) else {
        return false;
    };
    u.scheme() == "https"
        && u.host_str() == Some(UPDATE_MANIFEST_HOST)
        && u.port_or_known_default() == Some(443)
        && u.username().is_empty()
        && u.password().is_none()
        && u.path() == "/latest.json"
        && u.query().is_none()
        && u.fragment().is_none()
}

pub fn is_safe_external_url(url: &str) -> bool {
    let Ok(u) = Url::parse(url) else {
        return false;
    };
    u.scheme() == "https"
        && u.host_str().is_some_and(|host| !host.is_empty())
        && u.username().is_empty()
        && u.password().is_none()
}

#[derive(Deserialize)]
struct RawManifest {
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    version_code: Option<u64>,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    release_url: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    downloads: Option<BTreeMap<String, String>>,
    #[serde(default)]
    sha256: Option<BTreeMap<String, String>>,
}

pub fn parse_manifest(body: &str) -> Result<UpdateInfo, UpdateError> {
    let raw: RawManifest = serde_json::from_str(body)
        .map_err(|e| UpdateError::Decode(format!("invalid JSON: {e}")))?;
    let raw_version = raw
        .version
        .ok_or_else(|| UpdateError::Decode("missing version".to_string()))?;
    let trimmed_version = raw_version.trim();
    SemVer::parse(trimmed_version)
        .ok_or_else(|| UpdateError::Decode(format!("invalid version: {trimmed_version}")))?;
    let version = trimmed_version
        .strip_prefix('v')
        .or_else(|| trimmed_version.strip_prefix('V'))
        .unwrap_or(trimmed_version)
        .to_string();
    let release_url = raw
        .release_url
        .map(|u| u.trim().to_string())
        .filter(|u| is_safe_external_url(u))
        .ok_or_else(|| UpdateError::Decode("missing or invalid release_url".to_string()))?;
    let published_at = raw
        .published_at
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let notes = raw.notes.unwrap_or_default().trim().to_string();
    let downloads = raw
        .downloads
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(key, url)| {
            let key = key.trim().to_string();
            let url = url.trim().to_string();
            if key.is_empty() || !is_safe_external_url(&url) {
                None
            } else {
                Some((key, url))
            }
        })
        .collect();
    let sha256 = raw.sha256.unwrap_or_default();
    Ok(UpdateInfo {
        version,
        version_code: raw.version_code.unwrap_or(0),
        published_at,
        release_url,
        notes,
        downloads,
        sha256,
    })
}

pub fn fetch_latest() -> Result<UpdateInfo, UpdateError> {
    fetch_manifest(UPDATE_MANIFEST_URL)
}

pub fn fetch_manifest(url: &str) -> Result<UpdateInfo, UpdateError> {
    if !is_allowed_manifest_url(url) {
        return Err(UpdateError::InvalidUrl);
    }
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(Duration::from_secs(8))
        .timeout_write(Duration::from_secs(5))
        .timeout(Duration::from_secs(8))
        .redirects(0)
        .user_agent(USER_AGENT)
        .build();
    let resp = agent
        .get(url)
        .set("Accept", "application/json")
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(code, _) => UpdateError::Http(code),
            ureq::Error::Transport(t) => UpdateError::Network(t.to_string()),
        })?;
    let status = resp.status();
    if !(200..300).contains(&status) {
        return Err(UpdateError::Http(status));
    }
    let mut bytes = Vec::new();
    resp.into_reader()
        .take(MAX_MANIFEST_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| UpdateError::Network(e.to_string()))?;
    if bytes.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(UpdateError::Decode("manifest is too large".to_string()));
    }
    let body = String::from_utf8(bytes)
        .map_err(|e| UpdateError::Decode(format!("invalid UTF-8: {e}")))?;
    parse_manifest(&body)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL_MANIFEST: &str = r#"{
        "version": "0.3.0",
        "version_code": 4,
        "published_at": "2026-12-28",
        "release_url": "https://github.com/1hehaq/h1app/releases/tag/v0.3.0",
        "notes": "Fixes and improvements",
        "downloads": {
            "android_arm64": "https://github.com/1hehaq/h1app/releases/download/v0.3.0/h1app-arm64.apk",
            "android_x86_64": "https://github.com/1hehaq/h1app/releases/download/v0.3.0/h1app-x86_64.apk",
            "linux_x86_64": "https://github.com/1hehaq/h1app/releases/download/v0.3.0/h1app-linux-x86_64"
        },
        "sha256": {
            "android_arm64": "aaa",
            "android_x86_64": "bbb",
            "linux_x86_64": "ccc"
        }
    }"#;

    #[test]
    fn parses_full_manifest() {
        let info = parse_manifest(FULL_MANIFEST).expect("parse");
        assert_eq!(info.version, "0.3.0");
        assert_eq!(info.version_code, 4);
        assert_eq!(info.published_at.as_deref(), Some("2026-12-28"));
        assert_eq!(
            info.release_url,
            "https://github.com/1hehaq/h1app/releases/tag/v0.3.0"
        );
        assert_eq!(info.notes, "Fixes and improvements");
        assert_eq!(info.downloads.len(), 3);
        assert_eq!(
            info.sha256.get("linux_x86_64").map(String::as_str),
            Some("ccc")
        );
    }

    #[test]
    fn parses_minimal_manifest_with_defaults() {
        let info = parse_manifest(
            r#"{"version":"0.2.2","release_url":"https://github.com/1hehaq/h1app/releases"}"#,
        )
        .expect("parse");
        assert_eq!(info.version, "0.2.2");
        assert_eq!(info.version_code, 0);
        assert_eq!(info.published_at, None);
        assert_eq!(info.notes, "");
        assert!(info.downloads.is_empty());
        assert!(info.sha256.is_empty());
    }

    #[test]
    fn parses_null_optional_fields() {
        let info = parse_manifest(
            r#"{
                "version":"0.3.0",
                "release_url":"https://github.com/1hehaq/h1app/releases",
                "version_code":null,
                "published_at":null,
                "notes":null,
                "downloads":null,
                "sha256":null
            }"#,
        )
        .expect("parse");
        assert_eq!(info.version_code, 0);
        assert_eq!(info.published_at, None);
        assert_eq!(info.notes, "");
        assert!(info.downloads.is_empty());
        assert!(info.sha256.is_empty());
    }

    #[test]
    fn normalizes_v_prefix_and_ignores_unknown_fields() {
        let info = parse_manifest(
            r#"{"version":" v0.3.0 ","release_url":"https://github.com/1hehaq/h1app/releases","extra":true}"#,
        )
        .expect("parse");
        assert_eq!(info.version, "0.3.0");
    }

    #[test]
    fn rejects_missing_or_invalid_version() {
        for body in [
            r#"{"release_url":"https://github.com/1hehaq/h1app/releases"}"#,
            r#"{"version":"","release_url":"https://github.com/1hehaq/h1app/releases"}"#,
            r#"{"version":"abc","release_url":"https://github.com/1hehaq/h1app/releases"}"#,
            r#"{"version":"1.2","release_url":"https://github.com/1hehaq/h1app/releases"}"#,
            r#"{"version":"1.2.3.4","release_url":"https://github.com/1hehaq/h1app/releases"}"#,
            r#"{"version":"1.2.3-","release_url":"https://github.com/1hehaq/h1app/releases"}"#,
            r#"{"version":"1.2.3+","release_url":"https://github.com/1hehaq/h1app/releases"}"#,
            r#"{"version":"vv1.2.3","release_url":"https://github.com/1hehaq/h1app/releases"}"#,
        ] {
            let err = parse_manifest(body).expect_err(body);
            assert!(matches!(err, UpdateError::Decode(_)), "{body}: {err:?}");
        }
    }

    #[test]
    fn rejects_missing_or_unsafe_release_url() {
        for body in [
            r#"{"version":"0.3.0"}"#,
            r#"{"version":"0.3.0","release_url":""}"#,
            r#"{"version":"0.3.0","release_url":"http://github.com/1hehaq/h1app/releases"}"#,
            r#"{"version":"0.3.0","release_url":"https://user:pass@github.com/1hehaq/h1app/releases"}"#,
            r#"{"version":"0.3.0","release_url":"javascript:alert(1)"}"#,
            r#"{"version":"0.3.0","release_url":"not a url"}"#,
        ] {
            let err = parse_manifest(body).expect_err(body);
            assert!(matches!(err, UpdateError::Decode(_)), "{body}: {err:?}");
        }
    }

    #[test]
    fn drops_unsafe_download_urls() {
        let info = parse_manifest(
            r#"{
                "version":"0.3.0",
                "release_url":"https://github.com/1hehaq/h1app/releases",
                "downloads":{
                    "android_arm64":"https://github.com/1hehaq/h1app/releases/download/v0.3.0/app.apk",
                    "android_x86_64":"http://github.com/1hehaq/h1app/releases/download/v0.3.0/app.apk",
                    "linux_x86_64":"https://user:pass@github.com/1hehaq/h1app/releases/download/v0.3.0/app"
                }
            }"#,
        )
        .expect("parse");
        assert_eq!(info.downloads.len(), 1);
        assert!(info.downloads.contains_key("android_arm64"));
    }

    #[test]
    fn rejects_invalid_json_and_non_objects() {
        for body in ["", "not json", "[]", "\"hello\"", "null"] {
            let err = parse_manifest(body).expect_err(body);
            assert!(matches!(err, UpdateError::Decode(_)), "{body}: {err:?}");
        }
    }

    #[test]
    fn semver_parses_and_orders() {
        let mut versions: Vec<SemVer> = [
            "1.0.0", "0.10.0", "0.2.2", "0.2.1", "0.2.10", "2.0.0", "0.3.0",
        ]
        .into_iter()
        .map(|v| SemVer::parse(v).expect(v))
        .collect();
        versions.sort();
        let ordered: Vec<String> = versions.iter().map(ToString::to_string).collect();
        assert_eq!(
            ordered,
            ["0.2.1", "0.2.2", "0.2.10", "0.3.0", "0.10.0", "1.0.0", "2.0.0"]
        );
    }

    #[test]
    fn semver_ignores_prerelease_and_build_metadata() {
        assert_eq!(SemVer::parse("1.2.3-beta.1"), SemVer::parse("1.2.3"));
        assert_eq!(SemVer::parse("1.2.3+build.5"), SemVer::parse("1.2.3"));
        assert_eq!(SemVer::parse("1.2.3-rc.1+meta"), SemVer::parse("1.2.3"));
        assert_eq!(SemVer::parse("v1.2.3"), SemVer::parse("1.2.3"));
        assert_eq!(SemVer::parse(" V1.2.3 "), SemVer::parse("1.2.3"));
        assert!(SemVer::parse("1.2.3-beta.1").unwrap() < SemVer::parse("1.2.4").unwrap());
    }

    #[test]
    fn semver_rejects_invalid_versions() {
        for bad in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "1.2.x",
            "1..3",
            "01.2.3",
            "1.02.3",
            "1.2.03",
            "v",
            "vv1.2.3",
            "1.2.3-",
            "1.2.3+",
            "1.2.3-+meta",
            "1.2.3-alpha..1",
            "1.2.3-alpha_beta",
            "1.2.3+meta+more",
            "-1.2.3",
        ] {
            assert!(
                SemVer::parse(bad).is_none(),
                "expected rejection for {bad:?}"
            );
        }
    }

    #[test]
    fn update_info_compares_against_current_version() {
        let info = |version: &str| UpdateInfo {
            version: version.to_string(),
            version_code: 0,
            published_at: None,
            release_url: RELEASES_URL.to_string(),
            notes: String::new(),
            downloads: BTreeMap::new(),
            sha256: BTreeMap::new(),
        };
        assert!(info("0.3.0").is_newer_than("0.2.1"));
        assert!(info("0.2.2").is_newer_than("0.2.1"));
        assert!(info("1.0.0").is_newer_than("0.9.9"));
        assert!(!info("0.2.1").is_newer_than("0.2.1"));
        assert!(!info("0.2.0").is_newer_than("0.2.1"));
        assert!(!info("0.2.1-beta").is_newer_than("0.2.1"));
        assert!(info("0.2.2-beta").is_newer_than("0.2.1"));
        assert!(!info("0.3.0").is_newer_than("not-a-version"));
    }

    #[test]
    fn manifest_url_requires_exact_https_host_and_path() {
        assert!(is_allowed_manifest_url(UPDATE_MANIFEST_URL));
        assert!(is_allowed_manifest_url(
            "https://hackerone-app.vercel.app:443/latest.json"
        ));
        for bad in [
            "http://hackerone-app.vercel.app/latest.json",
            "https://hackerone-app.vercel.app.evil.com/latest.json",
            "https://evil.com/hackerone-app.vercel.app/latest.json",
            "https://hackerone-app.vercel.app@evil.com/latest.json",
            "https://user:pass@hackerone-app.vercel.app/latest.json",
            "https://hackerone-app.vercel.app:444/latest.json",
            "https://hackerone-app.vercel.app/other.json",
            "https://hackerone-app.vercel.app/latest.json?x=1",
            "https://hackerone-app.vercel.app/latest.json#frag",
            "https://hackerone-app.vercel.app/latest.json/",
            "https://sub.hackerone-app.vercel.app/latest.json",
            "not a url",
        ] {
            assert!(
                !is_allowed_manifest_url(bad),
                "expected rejection for {bad:?}"
            );
        }
    }

    #[test]
    fn external_urls_require_https_without_userinfo() {
        assert!(is_safe_external_url(
            "https://github.com/1hehaq/h1app/releases"
        ));
        assert!(is_safe_external_url(
            "https://hackerone-app.vercel.app/latest.json"
        ));
        for bad in [
            "http://github.com/1hehaq/h1app/releases",
            "https://user:pass@github.com/1hehaq/h1app/releases",
            "https://user@github.com/1hehaq/h1app/releases",
            "javascript:alert(1)",
            "file:///tmp/app.apk",
            "not a url",
            "",
        ] {
            assert!(
                !is_safe_external_url(bad),
                "expected rejection for {bad:?}"
            );
        }
    }

    #[test]
    fn selects_platform_download_and_falls_back_to_release_url() {
        let mut downloads = BTreeMap::new();
        downloads.insert(
            "android_arm64".to_string(),
            "https://github.com/1hehaq/h1app/releases/download/v0.3.0/arm64.apk".to_string(),
        );
        downloads.insert(
            "android_x86_64".to_string(),
            "https://github.com/1hehaq/h1app/releases/download/v0.3.0/x86_64.apk".to_string(),
        );
        downloads.insert(
            "linux_x86_64".to_string(),
            "https://github.com/1hehaq/h1app/releases/download/v0.3.0/linux".to_string(),
        );
        let info = UpdateInfo {
            version: "0.3.0".to_string(),
            version_code: 4,
            published_at: None,
            release_url: "https://github.com/1hehaq/h1app/releases/tag/v0.3.0".to_string(),
            notes: String::new(),
            downloads,
            sha256: BTreeMap::new(),
        };
        assert_eq!(
            info.download_url_for("android", "aarch64"),
            Some("https://github.com/1hehaq/h1app/releases/download/v0.3.0/arm64.apk")
        );
        assert_eq!(
            info.download_url_for("android", "arm64"),
            Some("https://github.com/1hehaq/h1app/releases/download/v0.3.0/arm64.apk")
        );
        assert_eq!(
            info.download_url_for("android", "x86_64"),
            Some("https://github.com/1hehaq/h1app/releases/download/v0.3.0/x86_64.apk")
        );
        assert_eq!(
            info.download_url_for("linux", "x86_64"),
            Some("https://github.com/1hehaq/h1app/releases/download/v0.3.0/linux")
        );
        assert_eq!(info.download_url_for("macos", "aarch64"), None);
        assert_eq!(platform_key("android", "aarch64"), Some("android_arm64"));
        assert_eq!(platform_key("android", "x86_64"), Some("android_x86_64"));
        assert_eq!(platform_key("linux", "x86_64"), Some("linux_x86_64"));
        assert_eq!(platform_key("windows", "x86_64"), None);

        let mut fallback = info.clone();
        fallback.downloads.clear();
        assert_eq!(
            fallback.target_url(),
            "https://github.com/1hehaq/h1app/releases/tag/v0.3.0"
        );

        let mut unsafe_download = info.clone();
        unsafe_download
            .downloads
            .insert("linux_x86_64".to_string(), "http://example.com/app".to_string());
        assert_eq!(unsafe_download.download_url_for("linux", "x86_64"), None);

        let mut unsafe_release = info.clone();
        unsafe_release.release_url = "http://example.com/release".to_string();
        unsafe_release.downloads.clear();
        assert_eq!(unsafe_release.target_url(), RELEASES_URL);
    }

    #[test]
    fn fetch_manifest_rejects_disallowed_urls_before_network() {
        assert_eq!(
            fetch_manifest("http://hackerone-app.vercel.app/latest.json"),
            Err(UpdateError::InvalidUrl)
        );
        assert_eq!(
            fetch_manifest("https://evil.com/latest.json"),
            Err(UpdateError::InvalidUrl)
        );
    }

    #[test]
    fn update_status_exposes_available_info() {
        let info = parse_manifest(FULL_MANIFEST).expect("parse");
        assert_eq!(UpdateStatus::Idle.available(), None);
        assert_eq!(UpdateStatus::Checking.available(), None);
        assert_eq!(UpdateStatus::UpToDate.available(), None);
        assert_eq!(
            UpdateStatus::Failed(UpdateError::InvalidUrl).available(),
            None
        );
        assert_eq!(
            UpdateStatus::Available(info.clone()).available(),
            Some(&info)
        );
    }
}
