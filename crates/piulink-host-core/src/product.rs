//! Packaged Windows product identity for VV远程.
//!
//! Non-Windows builds keep the upstream data-directory name so Linux and macOS
//! hosts stay on their existing local paths.

#[cfg(windows)]
pub const LOCAL_DATA_DIR: &str = "vvyc";
#[cfg(windows)]
pub const LEGACY_LOCAL_DATA_DIR: &str = "VVRemote";
#[cfg(not(windows))]
pub const LOCAL_DATA_DIR: &str = "PiuLink";

pub const PUBLISHER: &str = "vvyc";
pub const COMPANY_DIR: &str = "vvyc";
pub const CLIENT_INSTALL_DIR: &str = "vvyc Client";
pub const HOST_INSTALL_DIR: &str = "vvyc Host";
pub const LEGACY_COMPANY_DIR: &str = "VVRemote";
pub const LEGACY_CLIENT_INSTALL_DIR: &str = "VVRemote Client";
pub const LEGACY_HOST_INSTALL_DIR: &str = "VVRemote Host";
pub const CLIENT_EXE: &str = "vvyc.exe";
pub const CLIENT_CLI: &str = "vvyc-cli.exe";
pub const CLIENT_STREAM_EXE: &str = "vvyc-stream.exe";
pub const CLIENT_ICO: &str = "vv-remote.ico";
pub const CLIENT_PRODUCT_NAME: &str = "VV远程";
pub const SUITE_PRODUCT_NAME: &str = "VV远程";
pub const HOST_EXE: &str = "vvyc-host.exe";
pub const HOST_CLI: &str = "vvyc-host-cli.exe";
pub const HOST_SHARE_EXE: &str = "vvyc-share-target.exe";
pub const HOST_PRODUCT_NAME: &str = "VV远程 Host";
pub const STREAM_SERVICE: &str = "vvyc-host";
pub const STREAM_SERVICE_DISPLAY: &str = "VV远程 Streaming Service";
pub const STREAM_HOST_EXE: &str = "vvyc-stream-host.exe";
pub const STREAM_HOST_EXE_LEGACY: &str = "piulink-stream-host.exe";
pub const STREAM_SERVICE_EXE: &str = "vvyc-stream-service.exe";
pub const STREAM_SERVICE_EXE_LEGACY: &str = "piulink-stream-service.exe";
pub const DXGI_SDR_EXE: &str = "vvyc-dxgi-sdr.exe";
pub const DXGI_SDR_EXE_LEGACY: &str = "piulink-dxgi-sdr.exe";
pub const WEB_HOST_EXE: &str = "vvyc-web-host.exe";
pub const WEB_HOST_EXE_LEGACY: &str = "piulink-web-host.exe";
pub const DIRECT_EXE: &str = "vvyc-direct.exe";
pub const DIRECT_EXE_LEGACY: &str = "piulink-direct.exe";
pub const RESTORE_BUNDLE_EXE: &str = "vvyc-restore-bundle.exe";
pub const RESTORE_BUNDLE_EXE_LEGACY: &str = "piulink-restore-bundle.exe";
pub const PIPE_NAME: &str = "vvyc.Host.LocalAccess.v1";
pub const PIPE_PATH: &str = r"\\.\pipe\vvyc.Host.LocalAccess.v1";
pub const LEGACY_PIPE_PATH: &str = r"\\.\pipe\VVRemote.Host.LocalAccess.v1";
pub const HOST_REGISTRY: &str = r"Software\vvyc\Host";
pub const CLIENT_REGISTRY: &str = r"Software\vvyc\Client";
pub const APPEARANCE_REGISTRY: &str = r"Software\vvyc\Windows\Appearance";
pub const LEGACY_HOST_REGISTRY: &str = r"Software\VVRemote\Host";
pub const LEGACY_CLIENT_REGISTRY: &str = r"Software\VVRemote\Client";
pub const HOST_AUTOSTART: &str = "vvyc-host";
pub const CLIENT_AUTOSTART: &str = "vvyc";
pub const BUNDLE_UPGRADE_CODE: &str = "{A7C4E2B1-6D90-4F38-9C15-2E8B7A4D6F01}";
pub const HOST_CREDENTIAL_TARGET: &str = "vvyc/Host/Sunshine control";

pub fn client_data_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| windows_product_dir(&base).join("Client"))
}

/// Prefer `%LOCALAPPDATA%\vvyc`, and keep using `%LOCALAPPDATA%\VVRemote` until that folder can move.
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

/// Move leftover `VVRemote` folders onto `vvyc` when the new folder is still absent.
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
        crate::identity_migrate::migrate_windows_registry();
    }
}

/// Prefer the packaged vvyc filename, then the cargo/legacy filename used by local builds.
pub fn resolve_existing(
    dir: &std::path::Path,
    preferred: &str,
    legacy: &str,
) -> std::path::PathBuf {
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

pub fn stream_host_exe(dir: &std::path::Path) -> std::path::PathBuf {
    resolve_existing(dir, STREAM_HOST_EXE, STREAM_HOST_EXE_LEGACY)
}

pub fn direct_exe(dir: &std::path::Path) -> std::path::PathBuf {
    resolve_existing(dir, DIRECT_EXE, DIRECT_EXE_LEGACY)
}

pub fn is_stream_host_file_name(name: &str) -> bool {
    name.eq_ignore_ascii_case(STREAM_HOST_EXE) || name.eq_ignore_ascii_case(STREAM_HOST_EXE_LEGACY)
}

pub fn host_install_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("ProgramFiles")
        .or_else(|| std::env::var_os("ProgramW6432"))
        .map(|base| {
            let base = std::path::PathBuf::from(base);
            let current = base.join(COMPANY_DIR).join(HOST_INSTALL_DIR);
            let legacy = base.join(LEGACY_COMPANY_DIR).join(LEGACY_HOST_INSTALL_DIR);
            if current.is_dir() || !legacy.is_dir() {
                current
            } else {
                legacy
            }
        })
}
