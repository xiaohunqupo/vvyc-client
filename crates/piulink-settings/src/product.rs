#![allow(dead_code)]
//! Packaged Windows product identity for settings paths.
//! Keep in sync with `crates/piulink-host-core/src/product.rs`.

#[cfg(windows)]
pub const LOCAL_DATA_DIR: &str = "VVRemote";
#[cfg(not(windows))]
pub const LOCAL_DATA_DIR: &str = "PiuLink";
