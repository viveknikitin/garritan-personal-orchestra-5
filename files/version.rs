//! Static build info for Garritan Personal Orchestra 5.

pub const BUILD_VERSION: &str  = "v3.7.29";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "debb773f3e7c";
pub const BUILD_TIMESTAMP: u64 = 1733428805;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Garritan Personal Orchestra 5", BUILD_VERSION, BUILD_CHANNEL)
}
