#![allow(dead_code)]
//! Packaged Windows product identity for the streaming engine.
//! Keep in sync with `crates/piulink-host-core/src/product.rs`.

#[cfg(windows)]
pub const LOCAL_DATA_DIR: &str = "VVRemote";
#[cfg(not(windows))]
pub const LOCAL_DATA_DIR: &str = "PiuLink";

pub const HOST_EXE: &str = "vvyc-host.exe";
pub const HOST_INSTALL_DIR: &str = "VVRemote Host";
pub const COMPANY_DIR: &str = "VVRemote";
pub const STREAM_SERVICE: &str = "VVRemoteStream";
pub const PIPE_PATH: &str = r"\\.\pipe\VVRemote.Host.LocalAccess.v1";
pub const HOST_CREDENTIAL_TARGET: &str = "VVRemote/Host/Sunshine control";
pub const DEFAULT_HOST_LABEL: &str = "VVRemote";
