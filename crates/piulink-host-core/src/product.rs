//! Packaged Windows product identity for VV远程.
//!
//! Non-Windows builds keep the upstream data-directory name so Linux and macOS
//! hosts stay on their existing local paths.

#[cfg(windows)]
pub const LOCAL_DATA_DIR: &str = "VVRemote";
#[cfg(not(windows))]
pub const LOCAL_DATA_DIR: &str = "PiuLink";

pub const PUBLISHER: &str = "VVRemote";
pub const COMPANY_DIR: &str = "VVRemote";
pub const CLIENT_INSTALL_DIR: &str = "VVRemote Client";
pub const HOST_INSTALL_DIR: &str = "VVRemote Host";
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
pub const PIPE_NAME: &str = "VVRemote.Host.LocalAccess.v1";
pub const PIPE_PATH: &str = r"\\.\pipe\VVRemote.Host.LocalAccess.v1";
pub const HOST_REGISTRY: &str = r"Software\VVRemote\Host";
pub const CLIENT_REGISTRY: &str = r"Software\VVRemote\Client";
pub const APPEARANCE_REGISTRY: &str = r"Software\VVRemote\Windows\Appearance";
pub const HOST_AUTOSTART: &str = "VVRemoteHost";
pub const CLIENT_AUTOSTART: &str = "VVRemote";
pub const BUNDLE_UPGRADE_CODE: &str = "{A7C4E2B1-6D90-4F38-9C15-2E8B7A4D6F01}";
pub const HOST_CREDENTIAL_TARGET: &str = "VVRemote/Host/Sunshine control";

pub fn client_data_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(|base| std::path::PathBuf::from(base).join(LOCAL_DATA_DIR).join("Client"))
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
            std::path::PathBuf::from(base)
                .join(COMPANY_DIR)
                .join(HOST_INSTALL_DIR)
        })
}
