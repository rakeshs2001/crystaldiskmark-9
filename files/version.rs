//! Static build info for Crystaldiskmark 9.

pub const BUILD_VERSION: &str  = "v2.0.11";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "d10083ae509a";
pub const BUILD_TIMESTAMP: u64 = 1770273964;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Crystaldiskmark 9", BUILD_VERSION, BUILD_CHANNEL)
}
