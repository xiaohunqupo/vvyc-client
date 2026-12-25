#![allow(dead_code)]
//! Packaged Windows product identity for the stream player.
//! Keep in sync with `crates/piulink-host-core/src/product.rs`.

pub const LOCAL_DATA_DIR: &str = "vvyc";
pub const LEGACY_LOCAL_DATA_DIR: &str = "VVRemote";
pub const COMPANY_DIR: &str = "vvyc";

pub fn migrate_windows_product_dirs() {
    if let Some(base) = std::env::var_os("LOCALAPPDATA").filter(|value| !value.is_empty()) {
        let base = std::path::PathBuf::from(base);
        let current = base.join(LOCAL_DATA_DIR);
        let legacy = base.join(LEGACY_LOCAL_DATA_DIR);
        if !current.exists() && legacy.is_dir() {
            let _ = std::fs::rename(&legacy, &current);
        }
    }
}
pub const CLIENT_INSTALL_DIR: &str = "vvyc Client";
pub const CLIENT_ICO: &str = "vv-remote.ico";
pub const CLIENT_REGISTRY: &str = r"Software\vvyc\Client";
pub const APPEARANCE_REGISTRY: &str = r"Software\vvyc\Windows\Appearance";
