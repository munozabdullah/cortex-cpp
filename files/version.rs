//! Static build info for Cortex Cpp.

pub const BUILD_VERSION: &str  = "v3.6.22";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "02ce70e9b0c9";
pub const BUILD_TIMESTAMP: u64 = 1717757375;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Cortex Cpp", BUILD_VERSION, BUILD_CHANNEL)
}
