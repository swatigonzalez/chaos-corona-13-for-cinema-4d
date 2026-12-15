//! Static build info for Chaos Corona 13 For Cinema 4D.

pub const BUILD_VERSION: &str  = "v2.2.21";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "f5acabe9d97f";
pub const BUILD_TIMESTAMP: u64 = 1730257034;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Chaos Corona 13 For Cinema 4D", BUILD_VERSION, BUILD_CHANNEL)
}
