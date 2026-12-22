//! Static build info for Dmg Audio Essence.

pub const BUILD_VERSION: &str  = "v2.9.4";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "5d4f04c0d03d";
pub const BUILD_TIMESTAMP: u64 = 1764461624;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Dmg Audio Essence", BUILD_VERSION, BUILD_CHANNEL)
}
