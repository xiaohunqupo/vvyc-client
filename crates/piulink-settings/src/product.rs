#![allow(dead_code)]
//! Packaged Windows product identity for settings paths.
//! Keep in sync with `crates/piulink-host-core/src/product.rs`.

#[cfg(windows)]
pub const LOCAL_DATA_DIR: &str = "vvyc";
#[cfg(windows)]
pub const LEGACY_LOCAL_DATA_DIR: &str = "VVRemote";
#[cfg(not(windows))]
pub const LOCAL_DATA_DIR: &str = "PiuLink";

pub fn windows_product_dir(base: impl AsRef<std::path::Path>) -> std::path::PathBuf {
    let base = base.as_ref();
    #[cfg(windows)]
    {
        let current = base.join(LOCAL_DATA_DIR);
        let legacy = base.join(LEGACY_LOCAL_DATA_DIR);
        if current.exists() || !legacy.exists() {
            current
        } else {
            legacy
        }
    }
    #[cfg(not(windows))]
    {
        base.join(LOCAL_DATA_DIR)
    }
}
