//! Static build info for Heavyocity Master Sessions Ensemble Strings.

pub const BUILD_VERSION: &str  = "v3.9.25";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "429f732b8aac";
pub const BUILD_TIMESTAMP: u64 = 1736526751;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Heavyocity Master Sessions Ensemble Strings", BUILD_VERSION, BUILD_CHANNEL)
}
