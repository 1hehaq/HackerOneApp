//! HackerOne Hacker API client: Basic auth, JSON:API normalization, pagination, and error mapping.

use std::collections::HashSet;
use std::time::Duration;

use serde_json::Value;
use url::Url;

use crate::models::*;

pub const API_BASE: &str = "https://api.hackerone.com";
const USER_AGENT: &str = concat!(
    "HackerOne/",
    env!("CARGO_PKG_VERSION"),
    " (independent unofficial client)"
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    Unauthorized,
    Forbidden,
    NotFound,
    RateLimited,
    Conflict,
    Validation,
    Server,
    Network,
    Decode,
    Config,
}

#[derive(Clone, Debug)]
pub struct ApiError {
    pub kind: ErrorKind,
    pub status: Option<u16>,
    pub message: String,
    pub detail: Option<String>,
    pub retry_after: Option<u64>,
}

impl ApiError {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self { kind, status: None, message: message.into(), detail: None, retry_after: None }
    }

    pub fn title(&self) -> &'static str {
        match self.kind {
            ErrorKind::Unauthorized => "Check your username and token",
            ErrorKind::Forbidden => "Access denied",
            ErrorKind::NotFound => "Not found",
            ErrorKind::RateLimited => "Rate limited",
            ErrorKind::Conflict => "The data changed",
            ErrorKind::Validation => "Request could not be processed",
            ErrorKind::Server => "HackerOne is having trouble",
            ErrorKind::Network => "No connection",
            ErrorKind::Decode => "Unexpected response",
            ErrorKind::Config => "Setup problem",
        }
    }

    pub fn guidance(&self) -> String {
        if self.kind == ErrorKind::RateLimited {
            if let Some(secs) = self.retry_after {
                return format!("Too many requests. Try again in about {secs} seconds.");
            }
        }
        if let Some(detail) = &self.detail {
            if !detail.trim().is_empty() {
                return detail.clone();
            }
        }
        match self.kind {
            ErrorKind::Unauthorized => "The username or API token was not accepted. Check both values, or generate a new token on HackerOne.".to_string(),
            ErrorKind::Forbidden => "This token does not have access to that resource.".to_string(),
            ErrorKind::NotFound => "The item may have been removed, or your account cannot see it.".to_string(),
            ErrorKind::RateLimited => "Too many requests. Wait a moment and try again.".to_string(),
            ErrorKind::Conflict => "The data changed while it was being read. Try again.".to_string(),
            ErrorKind::Validation => "HackerOne could not process that request.".to_string(),
            ErrorKind::Server => "HackerOne returned a server error. Try again shortly.".to_string(),
            ErrorKind::Network => "Could not reach HackerOne. Check your connection and try again.".to_string(),
            ErrorKind::Decode => "HackerOne returned a response this app could not read.".to_string(),
            ErrorKind::Config => "The API client is not configured correctly.".to_string(),
        }
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ApiError {}

fn merge_page_items(out: &mut Vec<Value>, seen: &mut HashSet<String>, arr: &[Value]) -> usize {
    let mut new_items = 0usize;
    for item in arr {
        let id = item
            .get("id")
            .and_then(|v| v.as_str().map(str::to_string).or_else(|| Some(v.to_string())));
        if let Some(id) = id {
            if !seen.insert(id) {
                continue;
            }
        }
        out.push(item.clone());
        new_items += 1;
    }
    new_items
}

#[derive(Clone)]
pub struct ApiClient {
    username: String,
    token: String,
    base: String,
    agent: ureq::Agent,
}

impl ApiClient {
    pub fn new(username: impl Into<String>, token: impl Into<String>) -> Self {
        Self::with_base(username, token, API_BASE)
    }

    pub fn with_base(username: impl Into<String>, token: impl Into<String>, base: impl Into<String>) -> Self {
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(10))
            .timeout_read(Duration::from_secs(25))
            .timeout_write(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .user_agent(USER_AGENT)
            .build();
        Self {
            username: username.into(),
            token: token.into(),
            base: base.into().trim_end_matches('/').to_string(),
            agent,
        }
    }

    fn auth_header(&self) -> String {
        let raw = format!("{}:{}", self.username, self.token);
        format!("Basic {}", base64_encode(raw.as_bytes()))
    }

    fn url(&self, path: &str, query: &[(&str, &str)]) -> String {
        let mut url = if path.starts_with("http://") || path.starts_with("https://") {
            path.to_string()
        } else {
            format!("{}{}", self.base, path)
        };
        if !query.is_empty() {
            url.push('?');
            for (i, (k, v)) in query.iter().enumerate() {
                if i > 0 { url.push('&'); }
                url.push_str(&url_encode(k));
                url.push('=');
                url.push_str(&url_encode(v));
            }
        }
        url
    }

    fn request_once(&self, url: &str) -> Result<(u16, Option<u64>, String), ApiError> {
        let resp = self
            .agent
            .get(url)
            .set("Accept", "application/json")
            .set("Authorization", &self.auth_header())
            .call();
        match resp {
            Ok(r) => {
                let status = r.status();
                let retry = r.header("Retry-After").and_then(|s| s.trim().parse::<u64>().ok());
                let body = r.into_string().map_err(|e| ApiError::new(ErrorKind::Decode, format!("Read failed: {e}")))?;
                Ok((status, retry, body))
            }
            Err(ureq::Error::Status(status, r)) => {
                let retry = r.header("Retry-After").and_then(|s| s.trim().parse::<u64>().ok());
                let body = r.into_string().unwrap_or_default();
                Ok((status, retry, body))
            }
            Err(ureq::Error::Transport(t)) => {
                let msg = t.to_string();
                Err(ApiError::new(ErrorKind::Network, format!("Network error: {msg}")))
            }
        }
    }

    pub(crate) fn is_allowed_url(&self, url: &str) -> bool {
        let Ok(u) = Url::parse(url) else { return false; };
        let Ok(base) = Url::parse(&self.base) else { return false; };
        u.scheme() == "https"
            && u.host_str() == base.host_str()
            && u.port_or_known_default() == base.port_or_known_default()
            && u.username().is_empty()
            && u.password().is_none()
    }

    fn resolve_next(&self, next: &str) -> Option<String> {
        let base = Url::parse(&self.base).ok()?;
        let joined = base.join(next).ok()?;
        let s = joined.to_string();
        if self.is_allowed_url(&s) { Some(s) } else { None }
    }

    fn get_value(&self, path: &str, query: &[(&str, &str)]) -> Result<Value, ApiError> {
        let url = self.url(path, query);
        if !self.is_allowed_url(&url) {
            return Err(ApiError::new(ErrorKind::Config, "Refusing to request an unexpected host"));
        }
        let mut attempt = 0;
        loop {
            attempt += 1;
            let (status, retry_after, body) = self.request_once(&url)?;
            if (200..300).contains(&status) {
                return serde_json::from_str::<Value>(&body).map_err(|e| {
                    ApiError::new(ErrorKind::Decode, format!("Invalid JSON: {e}"))
                });
            }
            let detail = extract_error_detail(&body);
            let mut err = match status {
                400 => ApiError::new(ErrorKind::Validation, "Bad request"),
                401 => ApiError::new(ErrorKind::Unauthorized, "Unauthorized"),
                403 => ApiError::new(ErrorKind::Forbidden, "Forbidden"),
                404 => ApiError::new(ErrorKind::NotFound, "Not found"),
                406 => ApiError::new(ErrorKind::Decode, "The API rejected the requested format"),
                408 => ApiError::new(ErrorKind::Network, "Request timed out"),
                409 => ApiError::new(ErrorKind::Conflict, "Conflict"),
                422 => ApiError::new(ErrorKind::Validation, "Unprocessable entity"),
                429 => ApiError::new(ErrorKind::RateLimited, "Too many requests"),
                500..=599 => ApiError::new(ErrorKind::Server, format!("Server error ({status})")),
                _ => ApiError::new(ErrorKind::Decode, format!("Unexpected HTTP status {status}")),
            };
            err.status = Some(status);
            err.detail = detail;
            err.retry_after = retry_after;
            if attempt == 1 && matches!(status, 409 | 500 | 502 | 503 | 504) {
                std::thread::sleep(Duration::from_millis(450));
                continue;
            }
            return Err(err);
        }
    }

    fn get_all(&self, path: &str, query: &[(&str, &str)], max_pages: usize) -> Result<(Vec<Value>, bool), ApiError> {
        let mut out = Vec::new();
        let mut next: Option<String> = Some(self.url(path, query));
        let mut pages = 0;
        let mut truncated = false;
        while let Some(url) = next.take() {
            if pages >= max_pages {
                truncated = true;
                break;
            }
            pages += 1;
            let value = self.get_value(&url, &[])?;
            if let Some(arr) = value.get("data").and_then(|d| d.as_array()) {
                out.extend(arr.iter().cloned());
            } else if let Some(obj) = value.get("data") {
                out.push(obj.clone());
            }
            next = value
                .get("links")
                .and_then(|l| l.get("next"))
                .and_then(|n| n.as_str())
                .filter(|s| !s.is_empty())
                .and_then(|s| self.resolve_next(s));
        }
        Ok((out, truncated))
    }

    fn get_all_paged(
        &self,
        path: &str,
        query: &[(&str, &str)],
        page_size: usize,
        max_pages: usize,
    ) -> Result<(Vec<Value>, bool), ApiError> {
        let mut out = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        let mut truncated = false;
        for page in 1..=max_pages {
            let page_number = page.to_string();
            let size = page_size.to_string();
            let mut params: Vec<(&str, &str)> = query.to_vec();
            params.push(("page[number]", &page_number));
            params.push(("page[size]", &size));
            let url = self.url(path, &params);
            if !self.is_allowed_url(&url) {
                return Err(ApiError::new(ErrorKind::Config, "Refusing to request an unexpected host"));
            }
            let value = self.get_value(&url, &[])?;
            let Some(arr) = value.get("data").and_then(|d| d.as_array()) else {
                break;
            };
            if arr.is_empty() {
                break;
            }
            let new_items = merge_page_items(&mut out, &mut seen, arr);
            if new_items == 0 {
                break;
            }
            if page == max_pages {
                truncated = true;
            }
        }
        Ok((out, truncated))
    }

    pub fn validate(&self) -> Result<Profile, ApiError> {
        let v = self.get_value("/v1/hackers/me", &[])?;
        Ok(parse_profile(&v))
    }

    pub fn fetch_profile(&self) -> Result<Profile, ApiError> {
        self.validate()
    }

    pub fn fetch_reports(&self) -> Result<(Vec<ReportSummary>, bool), ApiError> {
        let (items, truncated) = self.get_all_paged(
            "/v1/hackers/me/reports",
            &[("sort", "-last_public_activity_at")],
            100,
            50,
        )?;
        Ok((items.iter().map(parse_report_summary).collect(), truncated))
    }

    pub fn fetch_report(&self, id: &str) -> Result<(ReportSummary, ReportDetail), ApiError> {
        let v = self.get_value(&format!("/v1/hackers/reports/{}", url_encode(id)), &[])?;
        Ok(parse_report_detail(&v))
    }

    pub fn fetch_notifications(&self) -> Result<Vec<Notification>, ApiError> {
        let (items, _) = self.get_all("/v1/hackers/me/notifications", &[("page[size]", "25")], 4)?;
        Ok(items.iter().map(parse_notification).collect())
    }

    pub fn fetch_programs(&self) -> Result<(Vec<ProgramSummary>, bool), ApiError> {
        let (items, truncated) = self.get_all("/v1/hackers/programs", &[("page[size]", "100")], 10)?;
        Ok((items.iter().map(parse_program_summary).collect(), truncated))
    }

    pub fn fetch_program(&self, handle: &str) -> Result<ProgramDetail, ApiError> {
        let v = self.get_value(&format!("/v1/hackers/programs/{}", url_encode(handle)), &[])?;
        Ok(parse_program_detail(&v))
    }

    pub fn fetch_program_extras(&self, handle: &str) -> ProgramExtras {
        let h = url_encode(handle);
        let mut extras = ProgramExtras::default();
        let mut errors: Vec<String> = Vec::new();

        match self.get_all(&format!("/v1/hackers/programs/{h}/structured_scopes"), &[("page[size]", "100")], 20) {
            Ok((items, _)) => extras.structured_scopes = items.iter().map(parse_structured_scope).collect(),
            Err(e) => errors.push(format!("Scope: {}", e.guidance())),
        }
        match self.get_value(&format!("/v1/hackers/programs/{h}/bounty_table"), &[]) {
            Ok(v) => extras.bounty_table = Some(parse_bounty_table(&v)),
            Err(e) if e.kind == ErrorKind::NotFound => {}
            Err(e) => errors.push(format!("Rewards: {}", e.guidance())),
        }
        match self.get_all(&format!("/v1/hackers/programs/{h}/updates"), &[("page[size]", "100")], 2) {
            Ok((items, _)) => extras.updates = items.iter().map(parse_program_update).collect(),
            Err(e) => errors.push(format!("Updates: {}", e.guidance())),
        }
        match self.get_all(&format!("/v1/hackers/programs/{h}/policy_versions"), &[("page[size]", "100")], 2) {
            Ok((items, _)) => extras.policy_versions = items.iter().map(parse_policy_version).collect(),
            Err(e) => errors.push(format!("Policy: {}", e.guidance())),
        }
        match self.get_all(&format!("/v1/hackers/programs/{h}/scope_exclusions"), &[], 1) {
            Ok((items, _)) => extras.scope_exclusions = items.iter().map(parse_scope_exclusion).collect(),
            Err(e) => errors.push(format!("Exclusions: {}", e.guidance())),
        }
        match self.get_all(&format!("/v1/hackers/programs/{h}/weaknesses"), &[("page[size]", "100")], 2) {
            Ok((items, _)) => extras.weaknesses = items.iter().map(parse_weakness).collect(),
            Err(e) => errors.push(format!("Weaknesses: {}", e.guidance())),
        }
        match self.get_all(&format!("/v1/hackers/programs/{h}/custom_fields"), &[("page[size]", "100")], 2) {
            Ok((items, _)) => extras.custom_fields = items.iter().map(parse_custom_field).collect(),
            Err(e) => errors.push(format!("Custom fields: {}", e.guidance())),
        }
        extras.loaded = errors.is_empty();
        if !errors.is_empty() {
            extras.error = Some(errors.join(" · "));
        }
        extras
    }

    pub fn fetch_balance(&self) -> Result<f64, ApiError> {
        let v = self.get_value("/v1/hackers/payments/balance", &[])?;
        let raw = v.get("data").and_then(|d| d.get("balance"));
        let value = raw.and_then(|b| b.as_f64().or_else(|| b.as_str().and_then(|s| s.parse::<f64>().ok())));
        value.ok_or_else(|| ApiError::new(ErrorKind::Decode, "Balance response was missing a number"))
    }

    pub fn fetch_earnings(&self) -> Result<Vec<Earning>, ApiError> {
        let (items, _) = self.get_all("/v1/hackers/payments/earnings", &[("page[size]", "100")], 10)?;
        Ok(items.iter().map(parse_earning).collect())
    }

    pub fn fetch_payouts(&self) -> Result<Vec<Payout>, ApiError> {
        let (items, _) = self.get_all("/v1/hackers/payments/payouts", &[("page[size]", "100")], 10)?;
        Ok(items.iter().map(parse_payout).collect())
    }

    pub fn fetch_invitations(&self) -> Result<Vec<Invitation>, ApiError> {
        let mut items: Vec<Value> = Vec::new();
        for kind in ["program", "pentest"] {
            let (part, _) = self.get_all(
                "/v1/hackers/me/invitations",
                &[("page[size]", "100"), ("filter[type]", kind)],
                4,
            )?;
            items.extend(part);
        }
        let mut seen = std::collections::HashSet::new();
        Ok(items
            .iter()
            .map(parse_invitation)
            .filter(|i| seen.insert(i.id.clone()))
            .collect())
    }

    pub fn fetch_hacktivity(&self) -> Result<Vec<HacktivityItem>, ApiError> {
        let (items, _) = self.get_all(
            "/v1/hackers/hacktivity",
            &[
                ("page[size]", "100"),
                ("sort", "-latest_disclosable_activity_at"),
                ("queryString", "disclosed:true"),
            ],
            6,
        )?;
        Ok(items
            .iter()
            .map(parse_hacktivity)
            .filter(|h| h.disclosed)
            .collect())
    }

    pub fn fetch_intents(&self) -> Result<Vec<ReportIntent>, ApiError> {
        let (items, _) = self.get_all("/v1/hackers/report_intents", &[("page[size]", "100")], 4)?;
        Ok(items.iter().map(parse_report_intent).collect())
    }
}

fn extract_error_detail(body: &str) -> Option<String> {
    let v: Value = serde_json::from_str(body).ok()?;
    if let Some(detail) = v.get("detail").and_then(|d| d.as_str()) {
        if !detail.trim().is_empty() { return Some(detail.to_string()); }
    }
    if let Some(errors) = v.get("errors").and_then(|e| e.as_array()) {
        let mut parts = Vec::new();
        for e in errors {
            let detail = e.get("detail").and_then(|d| d.as_str()).filter(|s| !s.trim().is_empty());
            let title = e.get("title").and_then(|t| t.as_str()).filter(|s| !s.trim().is_empty());
            if let Some(s) = detail {
                parts.push(s.to_string());
            } else if let Some(s) = title {
                parts.push(s.to_string());
            }
        }
        if !parts.is_empty() { return Some(parts.join(" · ")); }
    }
    if let Some(msg) = v.get("message").and_then(|m| m.as_str()) {
        if !msg.trim().is_empty() { return Some(msg.to_string()); }
    }
    None
}

pub fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    let mut i = 0;
    while i < input.len() {
        let b0 = input[i] as u32;
        let b1 = if i + 1 < input.len() { input[i + 1] as u32 } else { 0 };
        let b2 = if i + 2 < input.len() { input[i + 2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        if i + 1 < input.len() { out.push(TABLE[((n >> 6) & 63) as usize] as char); } else { out.push('='); }
        if i + 2 < input.len() { out.push(TABLE[(n & 63) as usize] as char); } else { out.push('='); }
        i += 3;
    }
    out
}

pub fn base64_decode(input: &str) -> Option<Vec<u8>> {
    let mut vals = Vec::with_capacity(input.len());
    let mut padding = 0usize;
    let mut seen_pad = false;
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' => {
                if seen_pad { return None; }
                vals.push(b - b'A');
            }
            b'a'..=b'z' => {
                if seen_pad { return None; }
                vals.push(b - b'a' + 26);
            }
            b'0'..=b'9' => {
                if seen_pad { return None; }
                vals.push(b - b'0' + 52);
            }
            b'+' => {
                if seen_pad { return None; }
                vals.push(62);
            }
            b'/' => {
                if seen_pad { return None; }
                vals.push(63);
            }
            b'=' => {
                seen_pad = true;
                padding += 1;
                if padding > 2 { return None; }
            }
            b'\n' | b'\r' | b' ' | b'\t' => continue,
            _ => return None,
        }
    }
    let rem = vals.len() % 4;
    if rem == 1 { return None; }
    if padding > 0 {
        let expected = (4 - rem) % 4;
        if padding != expected { return None; }
    }
    let mut out = Vec::with_capacity(vals.len() * 3 / 4);
    let mut i = 0;
    while i + 1 < vals.len() {
        let n = ((vals[i] as u32) << 18)
            | ((vals[i + 1] as u32) << 12)
            | ((vals.get(i + 2).copied().unwrap_or(0) as u32) << 6)
            | (vals.get(i + 3).copied().unwrap_or(0) as u32);
        out.push((n >> 16) as u8);
        if i + 2 < vals.len() { out.push((n >> 8) as u8); }
        if i + 3 < vals.len() { out.push(n as u8); }
        i += 4;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_round_trips() {
        for s in ["", "a", "ab", "abc", "user:token", "hello world"] {
            let enc = base64_encode(s.as_bytes());
            let dec = base64_decode(&enc).unwrap();
            assert_eq!(dec, s.as_bytes());
        }
    }

    #[test]
    fn url_encoding_handles_brackets_and_spaces() {
        assert_eq!(url_encode("page[size]"), "page%5Bsize%5D");
        assert_eq!(url_encode("a b"), "a%20b");
    }

    #[test]
    fn base64_matches_rfc4648_vectors_and_rejects_malformed() {
        for (plain, encoded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64_encode(plain.as_bytes()), encoded);
            assert_eq!(base64_decode(encoded).as_deref(), Some(plain.as_bytes()));
        }
        for bad in ["A", "AAAAA", "YQ==junk", "====", "YQ=", "YQ===", "!!!!", "Zg==="] {
            assert!(base64_decode(bad).is_none(), "expected rejection for {bad:?}");
        }
    }

    #[test]
    fn host_allowlist_requires_exact_https_origin() {
        let client = ApiClient::new("user", "token");
        assert!(client.is_allowed_url("https://api.hackerone.com/v1/hackers/me"));
        assert!(client.is_allowed_url("https://api.hackerone.com:443/v1/hackers/me"));
        assert!(!client.is_allowed_url("http://api.hackerone.com/v1/hackers/me"));
        assert!(!client.is_allowed_url("https://api.hackerone.com.evil.com/v1/hackers/me"));
        assert!(!client.is_allowed_url("https://api.hackerone.com@evil.com/v1/hackers/me"));
        assert!(!client.is_allowed_url("https://evil.com/v1/hackers/me"));
        assert!(!client.is_allowed_url("https://api.hackerone.com:444/v1/hackers/me"));
        assert!(!client.is_allowed_url("not a url"));
    }

    #[test]
    fn error_detail_reads_json_api_errors() {
        let body = r#"{"errors":[{"status":"401","title":"Unauthorized","detail":"No credentials were sent."}]}"#;
        assert_eq!(extract_error_detail(body).as_deref(), Some("No credentials were sent."));
        let empty_detail = r#"{"errors":[{"detail":"  ","title":"Unauthorized"}]}"#;
        assert_eq!(extract_error_detail(empty_detail).as_deref(), Some("Unauthorized"));
        let title_only = r#"{"errors":[{"title":"Forbidden"}]}"#;
        assert_eq!(extract_error_detail(title_only).as_deref(), Some("Forbidden"));
        let multiple = r#"{"errors":[{"detail":"First"},{"title":"Second"}]}"#;
        assert_eq!(extract_error_detail(multiple).as_deref(), Some("First · Second"));
        let top = r#"{"detail":"Top level"}"#;
        assert_eq!(extract_error_detail(top).as_deref(), Some("Top level"));
        let message = r#"{"message":"Plain message"}"#;
        assert_eq!(extract_error_detail(message).as_deref(), Some("Plain message"));
        assert!(extract_error_detail("not json").is_none());
        assert!(extract_error_detail("{}").is_none());
    }

    #[test]
    fn pagination_dedupes_repeated_ids() {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        let page1 = vec![serde_json::json!({"id": "1"}), serde_json::json!({"id": "2"})];
        let page2 = vec![serde_json::json!({"id": "2"}), serde_json::json!({"id": "3"})];
        assert_eq!(merge_page_items(&mut out, &mut seen, &page1), 2);
        assert_eq!(merge_page_items(&mut out, &mut seen, &page2), 1);
        assert_eq!(out.len(), 3);
    }

    #[test]
    fn rate_limit_guidance_prioritizes_retry_after() {
        let mut err = ApiError::new(ErrorKind::RateLimited, "Too many requests");
        err.retry_after = Some(42);
        err.detail = Some("Slow down".to_string());
        assert!(err.guidance().contains("42"));
    }
}
