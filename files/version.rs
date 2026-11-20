//! Static build info for Acustica Opal.

pub const BUILD_VERSION: &str  = "v3.2.15";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "ea844b6353b0";
pub const BUILD_TIMESTAMP: u64 = 1776357950;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Acustica Opal", BUILD_VERSION, BUILD_CHANNEL)
}
