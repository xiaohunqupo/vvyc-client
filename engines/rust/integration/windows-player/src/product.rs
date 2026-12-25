#![allow(dead_code)]
//! Packaged Windows product identity for the stream player.
//! Keep in sync with `crates/piulink-host-core/src/product.rs`.

pub const LOCAL_DATA_DIR: &str = "VVRemote";
pub const COMPANY_DIR: &str = "VVRemote";
pub const CLIENT_INSTALL_DIR: &str = "VVRemote Client";
pub const CLIENT_ICO: &str = "vv-remote.ico";
pub const CLIENT_REGISTRY: &str = r"Software\VVRemote\Client";
pub const APPEARANCE_REGISTRY: &str = r"Software\VVRemote\Windows\Appearance";
