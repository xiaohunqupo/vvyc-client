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
pub const STREAM_SERVICE: &str = "vvyc-host";
pub const PIPE_PATH: &str = r"\\.\pipe\VVRemote.Host.LocalAccess.v1";
pub const HOST_CREDENTIAL_TARGET: &str = "VVRemote/Host/Sunshine control";
pub const DEFAULT_HOST_LABEL: &str = "VVRemote";
pub const STREAM_HOST_EXE: &str = "vvyc-stream-host.exe";
pub const STREAM_HOST_EXE_LEGACY: &str = "piulink-stream-host.exe";
pub const DXGI_SDR_EXE: &str = "vvyc-dxgi-sdr.exe";
pub const DXGI_SDR_EXE_LEGACY: &str = "piulink-dxgi-sdr.exe";

pub fn resolve_existing(dir: &std::path::Path, preferred: &str, legacy: &str) -> std::path::PathBuf {
    let preferred_path = dir.join(preferred);
    if preferred_path.is_file() {
        return preferred_path;
    }
    let legacy_path = dir.join(legacy);
    if legacy_path.is_file() {
        legacy_path
    } else {
        preferred_path
    }
}

pub fn stream_host_beside(executable: &std::path::Path) -> std::path::PathBuf {
    let dir = executable.parent().unwrap_or_else(|| std::path::Path::new("."));
    resolve_existing(dir, STREAM_HOST_EXE, STREAM_HOST_EXE_LEGACY)
}

pub fn is_stream_host_file_name(name: &std::ffi::OsStr) -> bool {
    name.eq_ignore_ascii_case(STREAM_HOST_EXE) || name.eq_ignore_ascii_case(STREAM_HOST_EXE_LEGACY)
}

pub fn dxgi_sdr_beside(executable: &std::path::Path) -> std::path::PathBuf {
    if let Some(dir) = executable.parent() {
        let packaged = resolve_existing(&dir.join("codecs"), DXGI_SDR_EXE, DXGI_SDR_EXE_LEGACY);
        if packaged.is_file() {
            return packaged;
        }
        return resolve_existing(dir, DXGI_SDR_EXE, DXGI_SDR_EXE_LEGACY);
    }
    std::path::PathBuf::from(DXGI_SDR_EXE)
}
