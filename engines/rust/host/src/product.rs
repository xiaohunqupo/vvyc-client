#![allow(dead_code)]
//! Packaged Windows product identity for the streaming engine.
//! Keep in sync with `crates/piulink-host-core/src/product.rs`.

#[cfg(windows)]
pub const LOCAL_DATA_DIR: &str = "vvyc";
#[cfg(windows)]
pub const LEGACY_LOCAL_DATA_DIR: &str = "VVRemote";
#[cfg(not(windows))]
pub const LOCAL_DATA_DIR: &str = "PiuLink";

pub fn migrate_windows_product_dirs() {
    #[cfg(windows)]
    {
        for variable in ["LOCALAPPDATA", "ProgramData", "PIULINK_PROFILE_LOCALAPPDATA"] {
            if let Some(base) = std::env::var_os(variable).filter(|value| !value.is_empty()) {
                let base = std::path::PathBuf::from(base);
                let current = base.join(LOCAL_DATA_DIR);
                let legacy = base.join(LEGACY_LOCAL_DATA_DIR);
                if !current.exists() && legacy.is_dir() {
                    let _ = std::fs::rename(&legacy, &current);
                }
            }
        }
    }
}

pub const HOST_EXE: &str = "vvyc-host.exe";
pub const HOST_INSTALL_DIR: &str = "vvyc Host";
pub const COMPANY_DIR: &str = "vvyc";
pub const STREAM_SERVICE: &str = "vvyc-host";
pub const PIPE_PATH: &str = r"\\.\pipe\vvyc.Host.LocalAccess.v1";
pub const HOST_CREDENTIAL_TARGET: &str = "vvyc/Host/Sunshine control";
pub const DEFAULT_HOST_LABEL: &str = "vvyc";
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
