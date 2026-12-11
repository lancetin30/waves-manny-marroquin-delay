//! Static build info for Waves Manny Marroquin Delay.

pub const BUILD_VERSION: &str  = "v4.6.0";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "0f745ac772e9";
pub const BUILD_TIMESTAMP: u64 = 1736246734;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Waves Manny Marroquin Delay", BUILD_VERSION, BUILD_CHANNEL)
}
