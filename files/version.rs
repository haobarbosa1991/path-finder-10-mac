//! Static build info for Path Finder 10 Mac.

pub const BUILD_VERSION: &str  = "v1.5.3";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "08af3f1782af";
pub const BUILD_TIMESTAMP: u64 = 1717243964;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Path Finder 10 Mac", BUILD_VERSION, BUILD_CHANNEL)
}
