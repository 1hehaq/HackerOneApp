//! Local persistence: platform credential store for the token and cache key, encrypted app-private
//! cache, and non-secret preferences.

use std::fs;
use std::io::Write;
use std::path::PathBuf;

use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use rune::credentials::Credentials;
use rune::dirs::AppDirs;
use rune::prefs::Prefs;

use crate::api::{base64_decode, base64_encode};
use crate::models::{CacheData, Settings};

pub const APP_ID: &str = "dev.researcher.app";
const SERVICE_TOKEN: &str = "dev.researcher.app.token";
const SERVICE_CACHE_KEY: &str = "dev.researcher.app.cache_key";
const CACHE_FILE: &str = "cache.bin";
const MAGIC_ENC: &[u8; 4] = b"RSC1";

pub fn load_settings() -> Settings {
    let prefs = Prefs::open(APP_ID);
    if let Some(raw) = prefs.get::<String>("settings") {
        if let Ok(s) = serde_json::from_str::<Settings>(&raw) {
            return s;
        }
    }
    Settings::default_settings()
}

pub fn save_settings(settings: &Settings) -> Result<(), String> {
    let mut prefs = Prefs::open(APP_ID);
    let raw = serde_json::to_string(settings).map_err(|e| format!("Serialize settings: {e}"))?;
    prefs.set("settings", &raw).map_err(|e| format!("Save settings: {e}"))
}

pub fn load_session() -> Option<(String, String)> {
    let store = Credentials::system();
    let cred = store.read(SERVICE_TOKEN).ok().flatten()?;
    let token = String::from_utf8(cred.secret().to_vec()).ok()?;
    if token.trim().is_empty() {
        return None;
    }
    Some((cred.account().to_string(), token))
}

pub fn save_session(username: &str, token: &str) -> Result<(), String> {
    let store = Credentials::system();
    store
        .write(SERVICE_TOKEN, username, token.as_bytes())
        .map_err(|e| format!("Could not save the token in the device credential store: {e}"))
}

pub fn clear_session() -> Result<(), String> {
    let store = Credentials::system();
    let mut errors = Vec::new();
    if let Err(e) = store.delete(SERVICE_TOKEN) {
        errors.push(format!("token: {e}"));
    }
    if let Err(e) = store.delete(SERVICE_CACHE_KEY) {
        errors.push(format!("cache key: {e}"));
    }
    if let Err(e) = clear_cache() {
        errors.push(e);
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!("Could not erase credentials: {}", errors.join("; ")))
    }
}

fn cache_path() -> Option<PathBuf> {
    let dirs = AppDirs::new(APP_ID)?;
    Some(dirs.data().join(CACHE_FILE))
}

fn cache_key(create: bool) -> Option<[u8; 32]> {
    let store = Credentials::system();
    if let Ok(Some(cred)) = store.read(SERVICE_CACHE_KEY) {
        if cred.secret().len() == 32 {
            let mut key = [0u8; 32];
            key.copy_from_slice(cred.secret());
            return Some(key);
        }
        if let Some(decoded) = base64_decode(std::str::from_utf8(cred.secret()).unwrap_or("")) {
            if decoded.len() == 32 {
                let mut key = [0u8; 32];
                key.copy_from_slice(&decoded);
                return Some(key);
            }
        }
    }
    if !create {
        return None;
    }
    let mut key = [0u8; 32];
    if getrandom::getrandom(&mut key).is_err() {
        return None;
    }
    let encoded = base64_encode(&key);
    if store.write(SERVICE_CACHE_KEY, "cache", encoded.as_bytes()).is_err() {
        return None;
    }
    Some(key)
}

fn open_cache_bytes(bytes: &[u8], key: &[u8; 32]) -> Option<Vec<u8>> {
    if bytes.len() < 4 || &bytes[..4] != MAGIC_ENC {
        return None;
    }
    let payload = &bytes[4..];
    if payload.len() < 12 {
        return None;
    }
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let nonce = Nonce::from_slice(&payload[..12]);
    cipher.decrypt(nonce, &payload[12..]).ok()
}

fn seal_cache_bytes(plain: &[u8], key: &[u8; 32]) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(plain.len() + 32);
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let mut nonce_bytes = [0u8; 12];
    getrandom::getrandom(&mut nonce_bytes).map_err(|e| format!("Random: {e}"))?;
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher.encrypt(nonce, plain).map_err(|_| "Encrypt cache failed".to_string())?;
    out.extend_from_slice(MAGIC_ENC);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

pub fn load_cache() -> Option<CacheData> {
    let path = cache_path()?;
    let bytes = fs::read(path).ok()?;
    let key = cache_key(false)?;
    let plain = open_cache_bytes(&bytes, &key)?;
    serde_json::from_slice::<CacheData>(&plain).ok()
}

pub fn save_cache(data: &CacheData) -> Result<(), String> {
    let path = cache_path().ok_or_else(|| "No app data directory".to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Create data dir: {e}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(parent, fs::Permissions::from_mode(0o700));
        }
    }
    let plain = serde_json::to_vec(data).map_err(|e| format!("Serialize cache: {e}"))?;
    let key = cache_key(true).ok_or_else(|| "Cache key unavailable; refusing to write plaintext cache".to_string())?;
    let out = seal_cache_bytes(&plain, &key)?;
    let tmp = path.with_extension("tmp");
    {
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut f = opts.open(&tmp).map_err(|e| format!("Create cache: {e}"))?;
        f.write_all(&out).map_err(|e| format!("Write cache: {e}"))?;
        f.sync_all().map_err(|e| format!("Sync cache: {e}"))?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("Cache permissions: {e}"))?;
    }
    fs::rename(&tmp, &path).map_err(|e| format!("Replace cache: {e}"))?;
    Ok(())
}

pub fn clear_cache() -> Result<(), String> {
    if let Some(path) = cache_path() {
        for p in [path.clone(), path.with_extension("tmp")] {
            match fs::remove_file(&p) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(format!("Remove cache: {e}")),
            }
        }
    }
    Ok(())
}

pub fn wipe_local_data() -> Result<(), String> {
    let mut errors = Vec::new();
    if let Err(e) = clear_session() {
        errors.push(e);
    }
    let mut prefs = Prefs::open(APP_ID);
    for key in ["pending_route"] {
        if let Err(e) = prefs.remove(key) {
            errors.push(format!("{key}: {e}"));
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

pub fn save_pending_route(route: &str) -> Result<(), String> {
    let mut prefs = Prefs::open(APP_ID);
    prefs.set("pending_route", &route.to_string()).map_err(|e| format!("Save pending route: {e}"))
}

pub fn take_pending_route() -> Option<String> {
    let mut prefs = Prefs::open(APP_ID);
    let route = prefs.get::<String>("pending_route");
    if route.is_some() {
        let _ = prefs.remove("pending_route");
    }
    route
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_round_trip_with_fixed_key() {
        let mut data = CacheData::default();
        data.username = "alice".to_string();
        data.reports.push(crate::models::ReportSummary { id: "1".into(), title: "Test".into(), ..Default::default() });
        let plain = serde_json::to_vec(&data).expect("serialize");
        let key = [7u8; 32];
        let sealed = seal_cache_bytes(&plain, &key).expect("seal");
        assert_eq!(&sealed[..4], MAGIC_ENC);
        let opened = open_cache_bytes(&sealed, &key).expect("open");
        let loaded: CacheData = serde_json::from_slice(&opened).expect("deserialize");
        assert_eq!(loaded.username, "alice");
        assert_eq!(loaded.reports.len(), 1);
        assert!(open_cache_bytes(&sealed, &[8u8; 32]).is_none());
        let mut tampered = sealed.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 0x01;
        assert!(open_cache_bytes(&tampered, &key).is_none());
    }

    #[test]
    fn seal_uses_unique_nonces_and_rejects_truncation() {
        let key = [9u8; 32];
        let a = seal_cache_bytes(b"same", &key).expect("seal a");
        let b = seal_cache_bytes(b"same", &key).expect("seal b");
        assert_ne!(a, b);
        assert!(open_cache_bytes(&a[..4], &key).is_none());
        assert!(open_cache_bytes(&a[..10], &key).is_none());
        let mut wrong_magic = a.clone();
        wrong_magic[0] = b'X';
        assert!(open_cache_bytes(&wrong_magic, &key).is_none());
    }

    #[test]
    fn plaintext_cache_is_rejected() {
        let plain = b"{\"username\":\"alice\"}";
        let mut legacy = b"H1P1".to_vec();
        legacy.extend_from_slice(plain);
        assert!(open_cache_bytes(&legacy, &[7u8; 32]).is_none());
        assert!(open_cache_bytes(&legacy, &[0u8; 32]).is_none());
    }

    #[test]
    fn settings_defaults_are_preserved_for_partial_json() {
        let s: Settings = serde_json::from_str(r#"{"theme":"light"}"#).expect("parse");
        assert_eq!(s.theme, "light");
        assert!(s.notifications_enabled);
        assert_eq!(s.poll_seconds, 30);
        assert!(s.capture_block);
        assert!(s.compact);
    }
}
