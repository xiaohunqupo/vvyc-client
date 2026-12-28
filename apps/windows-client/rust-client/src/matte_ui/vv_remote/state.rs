use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ProductMode {
    VvRemote,
    Community,
}

impl ProductMode {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::VvRemote => "vv-remote",
            Self::Community => "community",
        }
    }

    fn parse(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "community" | "piulink" => Self::Community,
            _ => Self::VvRemote,
        }
    }

    /// Default is VVYC. The original PiuLink matte UI is opt-in via flag or env.
    /// `--classic-ui` / `--original-ui` never reach this resolver: `run_window`
    /// sends those launches to the Win32 workbench instead.
    pub(crate) fn resolve_from(
        args: impl IntoIterator<Item = impl AsRef<str>>,
        env: Option<&str>,
    ) -> Self {
        if args
            .into_iter()
            .any(|arg| matches!(arg.as_ref(), "--piulink-ui" | "--community-ui"))
        {
            return Self::Community;
        }
        env.map(Self::parse)
            .filter(|mode| *mode == Self::Community)
            .unwrap_or(Self::VvRemote)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VvPane {
    Device,
    All,
    VvDevices,
    PiuDevices,
    Settings,
    Assist,
    Favorites,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VvSettingsTab {
    General,
    Security,
    Keyboard,
    Network,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VvIntent {
    Control,
    View,
    Files,
    Terminal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AssistShareMode {
    VvRemote,
    PiuLink,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VvMorePage {
    About,
    Help,
    Support,
    AddDevice,
    Update,
}

pub(crate) struct VvRemoteState {
    pub(crate) product_mode: ProductMode,
    pub(crate) email: String,
    pub(crate) password: String,
    pub(crate) server: String,
    pub(crate) status: String,
    pub(crate) logged_in: bool,
    pub(crate) login_skipped: bool,
    pub(crate) login_gate: bool,
    pub(crate) busy: bool,
    pub(crate) cloud_hosts: Vec<crate::vvyc::CloudHost>,
    pub(crate) selected_id: String,
    pub(crate) pane: VvPane,
    pub(crate) devices_open: bool,
    pub(crate) piulink_open: bool,
    pub(crate) assist_open: bool,
    pub(crate) assist_input: String,
    pub(crate) favorites: Vec<String>,
    pub(crate) user_picked: bool,
    pub(crate) settings_tab: VvSettingsTab,
    pub(crate) client_lock_enabled: bool,
    pub(crate) client_lock_configured: bool,
    pub(crate) lock_expanded: bool,
    pub(crate) lock_on_assist: bool,
    pub(crate) lock_on_startup: bool,
    pub(crate) lock_on_minimize: bool,
    pub(crate) lock_setup_then_lock: bool,
    pub(crate) lock_change_open: bool,
    pub(crate) lock_disable_open: bool,
    pub(crate) assist_lock_hold: bool,
    pub(crate) lock_password: String,
    pub(crate) lock_password_confirm: String,
    pub(crate) lock_current: String,
    pub(crate) host_password_current: String,
    pub(crate) host_password_new: String,
    pub(crate) revealed_password: String,
    pub(crate) local_device_code: String,
    pub(crate) local_assist_code: String,
    pub(crate) assist_code_visible: bool,
    pub(crate) assist_verify_mode: crate::vvyc::AssistVerifyMode,
    pub(crate) assist_verify_open: bool,
    pub(crate) assist_verify_pending: Option<crate::vvyc::AssistVerifyMode>,
    pub(crate) assist_refresh_policy: crate::vvyc::AssistRefreshPolicy,
    pub(crate) assist_refresh_open: bool,
    pub(crate) assist_refresh_sub_open: bool,
    pub(crate) custom_assist_code: String,
    pub(crate) custom_code_visible: bool,
    pub(crate) custom_code_editing: bool,
    pub(crate) custom_code_draft: String,
    pub(crate) partner_id: String,
    pub(crate) partner_code: String,
    pub(crate) partner_code_prompt: bool,
    pub(crate) assist_share: AssistShareMode,
    pub(crate) assist_access: bool,
    pub(crate) lan_stealth: bool,
    pub(crate) lan_checked: bool,
    pub(crate) lan_reachable: Vec<String>,
    pub(crate) account_menu_open: bool,
    pub(crate) more_menu_open: bool,
    pub(crate) vdd_warn_open: bool,
    pub(crate) more_page: Option<VvMorePage>,
    pub(crate) client_locked: bool,
    pub(crate) lock_unlocking: bool,
    pub(crate) lock_password_visible: bool,
    pub(crate) client_lock_draft: String,
    pub(crate) lock_setup_open: bool,
    pub(crate) lock_error: String,
    pub(crate) lock_fail_count: u32,
    pub(crate) lock_account_offer: bool,
    pub(crate) lock_account_mode: bool,
    pub(crate) lock_account_draft: String,
    pub(crate) lock_account_visible: bool,
    pub(crate) lock_account_busy: bool,
    pub(crate) host_targets: HashMap<String, String>,
    pub(crate) incoming_since: Option<Instant>,
    pub(crate) session_tick: u64,
}

impl VvRemoteState {
    pub(crate) fn new() -> Self {
        Self {
            product_mode: load_product_mode(),
            email: crate::vvyc::load_session()
                .map(|s| s.email)
                .unwrap_or_default(),
            password: String::new(),
            server: crate::vvyc::default_server(),
            status: String::new(),
            logged_in: crate::vvyc::load_session().is_some(),
            login_skipped: load_login_skipped(),
            login_gate: false,
            busy: false,
            cloud_hosts: Vec::new(),
            selected_id: "local".into(),
            pane: VvPane::Device,
            devices_open: true,
            piulink_open: true,
            assist_open: true,
            assist_input: String::new(),
            favorites: load_favorites(),
            user_picked: false,
            settings_tab: VvSettingsTab::General,
            client_lock_enabled: client_lock_enabled(),
            client_lock_configured: client_lock_configured(),
            lock_expanded: client_lock_enabled(),
            lock_on_assist: client_lock_prefs().lock_on_assist,
            lock_on_startup: client_lock_prefs().lock_on_startup,
            lock_on_minimize: client_lock_prefs().lock_on_minimize,
            lock_setup_then_lock: false,
            lock_change_open: false,
            lock_disable_open: false,
            assist_lock_hold: false,
            lock_password: String::new(),
            lock_password_confirm: String::new(),
            lock_current: String::new(),
            host_password_current: String::new(),
            host_password_new: String::new(),
            revealed_password: String::new(),
            local_device_code: String::new(),
            local_assist_code: crate::vvyc::load_or_create_assist_code(),
            assist_code_visible: false,
            assist_verify_mode: crate::vvyc::assist_verify_mode(),
            assist_verify_open: false,
            assist_verify_pending: None,
            assist_refresh_policy: crate::vvyc::assist_refresh_policy(),
            assist_refresh_open: false,
            assist_refresh_sub_open: false,
            custom_assist_code: crate::vvyc::load_custom_assist_code(),
            custom_code_visible: false,
            custom_code_editing: false,
            custom_code_draft: String::new(),
            partner_id: String::new(),
            partner_code: String::new(),
            partner_code_prompt: false,
            assist_share: AssistShareMode::VvRemote,
            assist_access: crate::vvyc::assist_access_enabled(),
            lan_stealth: crate::settings::lan_stealth_enabled(),
            lan_checked: false,
            lan_reachable: Vec::new(),
            account_menu_open: false,
            more_menu_open: false,
            vdd_warn_open: false,
            more_page: None,
            client_locked: client_lock_enabled() && client_lock_prefs().lock_on_startup,
            lock_unlocking: false,
            lock_password_visible: false,
            client_lock_draft: String::new(),
            lock_setup_open: false,
            lock_error: String::new(),
            lock_fail_count: unlock_fail_count(),
            lock_account_offer: unlock_fail_count() >= 3,
            lock_account_mode: false,
            lock_account_draft: String::new(),
            lock_account_visible: false,
            lock_account_busy: false,
            host_targets: HashMap::new(),
            incoming_since: None,
            session_tick: 0,
        }
    }

    pub(crate) fn select_device(&mut self, id: impl Into<String>) {
        self.selected_id = id.into();
        self.pane = VvPane::Device;
        self.user_picked = true;
        self.login_gate = false;
    }

    pub(crate) fn selected_host(&self) -> Option<&crate::vvyc::CloudHost> {
        self.cloud_hosts.iter().find(|host| host.id == self.selected_id)
    }

    pub(crate) fn sync_selection(&mut self) {
        if self.user_picked
            && (self.selected_id == "local"
                || self.selected_id.starts_with("piu:")
                || self.cloud_hosts.iter().any(|host| host.id == self.selected_id))
        {
            return;
        }
        if self.cloud_hosts.iter().any(|host| host.id == self.selected_id) {
            return;
        }
        if let Some(host) = self.cloud_hosts.first() {
            self.selected_id = host.id.clone();
            self.pane = VvPane::Device;
        } else {
            self.selected_id = "local".into();
        }
    }

    pub(crate) fn is_favorite(&self, id: &str) -> bool {
        self.favorites.iter().any(|item| item == id)
    }

    pub(crate) fn toggle_favorite(&mut self, id: &str) {
        if let Some(index) = self.favorites.iter().position(|item| item == id) {
            self.favorites.remove(index);
        } else {
            self.favorites.push(id.to_string());
        }
        save_favorites(&self.favorites);
    }

    pub(crate) fn is_vv_remote(&self) -> bool {
        self.product_mode == ProductMode::VvRemote
    }

    pub(crate) fn remember_host_target(&mut self, host_id: &str, target: &str) {
        if host_id.is_empty() || target.is_empty() {
            return;
        }
        self.host_targets.insert(host_id.to_string(), target.to_string());
    }

    pub(crate) fn note_incoming_streams(&mut self, count: u32) {
        if count > 0 {
            if self.incoming_since.is_none() {
                self.incoming_since = Some(Instant::now());
            }
        } else {
            self.incoming_since = None;
        }
    }
}

pub(crate) fn format_session_duration(secs: u64) -> String {
    let hours = secs / 3600;
    let minutes = (secs % 3600) / 60;
    let seconds = secs % 60;
    format!("{hours:02}:{minutes:02}:{seconds:02}")
}

#[cfg(test)]
mod tests {
    use super::{format_session_duration, ProductMode};

    #[test]
    fn session_duration_uses_clock_format() {
        assert_eq!(format_session_duration(0), "00:00:00");
        assert_eq!(format_session_duration(241), "00:04:01");
        assert_eq!(format_session_duration(3661), "01:01:01");
    }

    #[test]
    fn default_client_ui_is_vvyc_unless_original_flag_is_set() {
        assert_eq!(
            ProductMode::resolve_from(["vvyc.exe"], None),
            ProductMode::VvRemote
        );
        assert_eq!(
            ProductMode::resolve_from(["vvyc.exe", "--piulink-ui"], None),
            ProductMode::Community
        );
        assert_eq!(
            ProductMode::resolve_from(["vvyc.exe", "--community-ui"], None),
            ProductMode::Community
        );
        assert_eq!(
            ProductMode::resolve_from(["vvyc.exe"], Some("piulink")),
            ProductMode::Community
        );
        assert_eq!(
            ProductMode::resolve_from(["vvyc.exe"], Some("vvyc")),
            ProductMode::VvRemote
        );
        assert_eq!(
            ProductMode::resolve_from(["vvyc.exe", "--classic-ui"], None),
            ProductMode::VvRemote,
            "classic Win32 UI is selected in lib.rs, not as a matte product mode"
        );
        assert_eq!(
            ProductMode::resolve_from(["vvyc.exe", "--original-ui"], None),
            ProductMode::VvRemote,
            "original Win32 UI is selected in lib.rs, not as a matte product mode"
        );
        assert_eq!(
            ProductMode::resolve_from(["vvyc.exe"], Some("classic")),
            ProductMode::VvRemote
        );
        assert_eq!(
            ProductMode::resolve_from(["vvyc.exe"], Some("original")),
            ProductMode::VvRemote
        );
    }
}

fn mode_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("VVYC").join("ui-mode.txt"))
}

/// Default launch uses the VVYC UI. A previously saved `community` mode is
/// ignored so the product no longer silently falls back to the original shell.
pub(crate) fn load_product_mode() -> ProductMode {
    ProductMode::resolve_from(
        std::env::args_os().filter_map(|arg| arg.to_str().map(str::to_owned)),
        std::env::var("VVYC_CLIENT_UI").ok().as_deref(),
    )
}

pub(crate) fn community_ui_requested() -> bool {
    load_product_mode() == ProductMode::Community
}

pub(crate) fn piu_device_id(target: &str) -> String {
    format!("piu:{target}")
}

pub(crate) fn piu_target(id: &str) -> Option<&str> {
    id.strip_prefix("piu:")
}

fn favorites_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("VVYC").join("favorites.json"))
}

fn load_favorites() -> Vec<String> {
    favorites_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save_favorites(favorites: &[String]) {
    if let Some(path) = favorites_path() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(favorites) {
            let _ = std::fs::write(path, text);
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct ClientLockFile {
    enabled: bool,
    salt: String,
    hash: String,
    #[serde(default = "default_true")]
    lock_on_assist: bool,
    #[serde(default)]
    lock_on_startup: bool,
    #[serde(default)]
    lock_on_minimize: bool,
    #[serde(default)]
    unlock_failures: u32,
    #[serde(default)]
    unlock_retry_at: u64,
}

#[derive(Clone, Copy)]
pub(crate) struct ClientLockPrefs {
    pub(crate) lock_on_assist: bool,
    pub(crate) lock_on_startup: bool,
    pub(crate) lock_on_minimize: bool,
}

fn client_lock_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("VVYC").join("client-lock.json"))
}

fn lock_cache() -> &'static Mutex<Option<ClientLockFile>> {
    static CACHE: OnceLock<Mutex<Option<ClientLockFile>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

fn read_json_lock() -> Option<ClientLockFile> {
    client_lock_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
}

fn lock_secret_eq(left: &ClientLockFile, right: &ClientLockFile) -> bool {
    left.enabled == right.enabled
        && left.salt == right.salt
        && left.hash == right.hash
        && left.lock_on_assist == right.lock_on_assist
        && left.lock_on_startup == right.lock_on_startup
        && left.lock_on_minimize == right.lock_on_minimize
}

fn merge_lock_failures(trusted: &ClientLockFile, other: &ClientLockFile) -> ClientLockFile {
    let mut merged = trusted.clone();
    merged.unlock_failures = trusted.unlock_failures.max(other.unlock_failures);
    merged.unlock_retry_at = trusted.unlock_retry_at.max(other.unlock_retry_at);
    merged
}

fn bootstrap_client_lock() -> Option<ClientLockFile> {
    let sealed = read_sealed_lock();
    let json = read_json_lock();
    match (sealed, json) {
        (Some(seal), Some(json)) if lock_secret_eq(&seal, &json) => {
            Some(merge_lock_failures(&seal, &json))
        }
        (Some(seal), _) => Some(seal),
        (None, Some(json)) => Some(json),
        (None, None) => None,
    }
}

fn load_client_lock() -> Option<ClientLockFile> {
    reconcile_client_lock();
    lock_cache()
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .clone()
}

pub(crate) fn reconcile_client_lock() {
    let mut cache = lock_cache().lock().unwrap_or_else(|err| err.into_inner());
    if cache.is_none() {
        *cache = bootstrap_client_lock();
    }
    let Some(trusted) = cache.clone() else {
        return;
    };
    let json = read_json_lock();
    let restored = match json {
        Some(disk) if lock_secret_eq(&disk, &trusted) => merge_lock_failures(&trusted, &disk),
        _ => trusted,
    };
    let json_ok = read_json_lock().is_some_and(|disk| {
        lock_secret_eq(&disk, &restored)
            && disk.unlock_failures == restored.unlock_failures
            && disk.unlock_retry_at == restored.unlock_retry_at
    });
    let seal_ok = read_sealed_lock().is_some_and(|seal| lock_secret_eq(&seal, &restored));
    if !json_ok || !seal_ok {
        let _ = write_lock_stores(&restored);
    }
    *cache = Some(restored);
}

pub(crate) fn persist_client_lock_on_exit() {
    reconcile_client_lock();
    if let Some(lock) = lock_cache()
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .clone()
    {
        let _ = write_lock_stores(&lock);
    }
}

pub(crate) fn client_lock_enabled() -> bool {
    load_client_lock().is_some_and(|lock| lock.enabled && !lock.hash.is_empty())
}

pub(crate) fn client_lock_configured() -> bool {
    load_client_lock().is_some_and(|lock| !lock.hash.is_empty())
}

pub(crate) fn client_lock_prefs() -> ClientLockPrefs {
    let lock = load_client_lock();
    ClientLockPrefs {
        lock_on_assist: lock.as_ref().map(|item| item.lock_on_assist).unwrap_or(true),
        lock_on_startup: lock.as_ref().is_some_and(|item| item.lock_on_startup),
        lock_on_minimize: lock.as_ref().is_some_and(|item| item.lock_on_minimize),
    }
}

fn lock_file_or_default() -> ClientLockFile {
    load_client_lock().unwrap_or(ClientLockFile {
        enabled: false,
        salt: String::new(),
        hash: String::new(),
        lock_on_assist: true,
        lock_on_startup: false,
        lock_on_minimize: false,
        unlock_failures: 0,
        unlock_retry_at: 0,
    })
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|value| value.as_secs())
        .unwrap_or(0)
}

pub(crate) fn unlock_fail_count() -> u32 {
    load_client_lock().map(|lock| lock.unlock_failures).unwrap_or(0)
}

pub(crate) fn unlock_retry_remaining() -> u64 {
    let retry_at = load_client_lock().map(|lock| lock.unlock_retry_at).unwrap_or(0);
    retry_at.saturating_sub(now_secs())
}

pub(crate) fn record_unlock_failure() -> u32 {
    let mut lock = lock_file_or_default();
    lock.unlock_failures = lock.unlock_failures.saturating_add(1);
    let wait = if lock.unlock_failures >= 3 { 8 } else { 2 };
    lock.unlock_retry_at = now_secs().saturating_add(wait);
    let failures = lock.unlock_failures;
    let _ = write_client_lock(&lock);
    failures
}

pub(crate) fn clear_unlock_failures() {
    let mut lock = lock_file_or_default();
    if lock.unlock_failures == 0 && lock.unlock_retry_at == 0 {
        return;
    }
    lock.unlock_failures = 0;
    lock.unlock_retry_at = 0;
    let _ = write_client_lock(&lock);
}

pub(crate) fn save_client_lock_prefs(prefs: ClientLockPrefs) -> Result<(), String> {
    let mut lock = lock_file_or_default();
    lock.lock_on_assist = prefs.lock_on_assist;
    lock.lock_on_startup = prefs.lock_on_startup;
    lock.lock_on_minimize = prefs.lock_on_minimize;
    write_client_lock(&lock)
}

pub(crate) fn set_client_lock_enabled(enabled: bool) -> Result<(), String> {
    let mut lock = lock_file_or_default();
    if lock.hash.is_empty() {
        return Err("请先设置安全密码。".into());
    }
    lock.enabled = enabled;
    write_client_lock(&lock)
}

fn hash_lock_password(salt: &str, password: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(salt.as_bytes());
    hasher.update(password.as_bytes());
    let mut digest = hasher.finalize();
    for _ in 0..12_000 {
        let mut next = Sha256::new();
        next.update(digest);
        next.update(salt.as_bytes());
        digest = next.finalize();
    }
    format!("{digest:x}")
}

fn write_client_lock(lock: &ClientLockFile) -> Result<(), String> {
    write_lock_stores(lock)?;
    *lock_cache().lock().unwrap_or_else(|err| err.into_inner()) = Some(lock.clone());
    Ok(())
}

fn write_lock_stores(lock: &ClientLockFile) -> Result<(), String> {
    let path = client_lock_path().ok_or_else(|| "无法定位本地配置目录。".to_string())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    let text = serde_json::to_string_pretty(lock).map_err(|err| err.to_string())?;
    std::fs::write(&path, &text).map_err(|err| err.to_string())?;
    let sealed = seal_lock_bytes(text.as_bytes())?;
    let seal_path = path.with_file_name("client-lock.seal");
    std::fs::write(seal_path, &sealed).map_err(|err| err.to_string())?;
    let _ = write_registry_seal(&sealed);
    Ok(())
}

fn client_lock_seal_path() -> Option<PathBuf> {
    client_lock_path().map(|path| path.with_file_name("client-lock.seal"))
}

fn read_sealed_lock() -> Option<ClientLockFile> {
    let candidates = [
        client_lock_seal_path().and_then(|path| std::fs::read(path).ok()),
        read_registry_seal(),
    ];
    for bytes in candidates.into_iter().flatten() {
        let Ok(plain) = unseal_lock_bytes(&bytes) else {
            continue;
        };
        if let Ok(lock) = serde_json::from_slice(&plain) {
            return Some(lock);
        }
    }
    None
}

const LOCK_SEAL_ENTROPY: &[u8] = b"VVYC/client-lock/1";
const LOCK_REGISTRY_KEY: &str = r"Software\VVYC\Windows";
const LOCK_REGISTRY_VALUE: &str = "ClientLockSeal";

fn seal_lock_bytes(plain: &[u8]) -> Result<Vec<u8>, String> {
    dpapi_lock(plain, true)
}

fn unseal_lock_bytes(sealed: &[u8]) -> Result<Vec<u8>, String> {
    dpapi_lock(sealed, false)
}

fn dpapi_lock(bytes: &[u8], protect: bool) -> Result<Vec<u8>, String> {
    use std::ptr::null;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };
    if bytes.is_empty() || bytes.len() > 16 * 1024 {
        return Err("锁定配置长度无效。".into());
    }
    let input = CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_ptr().cast_mut(),
    };
    let entropy = CRYPT_INTEGER_BLOB {
        cbData: LOCK_SEAL_ENTROPY.len() as u32,
        pbData: LOCK_SEAL_ENTROPY.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    let ok = unsafe {
        if protect {
            CryptProtectData(
                &input,
                null(),
                &entropy,
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        } else {
            CryptUnprotectData(
                &input,
                std::ptr::null_mut(),
                &entropy,
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        }
    };
    if ok == 0 || output.pbData.is_null() {
        return Err("锁定配置加密封失败。".into());
    }
    let sealed = unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec() };
    unsafe {
        LocalFree(output.pbData.cast());
    }
    Ok(sealed)
}

fn wide_lock(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn write_registry_seal(sealed: &[u8]) -> Result<(), String> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_WRITE,
        REG_BINARY, REG_OPTION_NON_VOLATILE,
    };
    let path = wide_lock(LOCK_REGISTRY_KEY);
    let name = wide_lock(LOCK_REGISTRY_VALUE);
    let mut key: HKEY = null_mut();
    let created = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            path.as_ptr(),
            0,
            null_mut(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            null(),
            &mut key,
            null_mut(),
        )
    };
    if created != ERROR_SUCCESS || key.is_null() {
        return Err("无法保存锁定配置。".into());
    }
    let written = unsafe {
        RegSetValueExW(
            key,
            name.as_ptr(),
            0,
            REG_BINARY,
            sealed.as_ptr(),
            sealed.len() as u32,
        )
    };
    unsafe {
        RegCloseKey(key);
    }
    if written == ERROR_SUCCESS {
        Ok(())
    } else {
        Err("无法保存锁定配置。".into())
    }
}

fn read_registry_seal() -> Option<Vec<u8>> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegGetValueW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, KEY_READ, RRF_RT_REG_BINARY,
    };
    let path = wide_lock(LOCK_REGISTRY_KEY);
    let name = wide_lock(LOCK_REGISTRY_VALUE);
    let mut key: HKEY = null_mut();
    let opened = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, KEY_READ, &mut key) };
    if opened != ERROR_SUCCESS || key.is_null() {
        return None;
    }
    let mut bytes = 0u32;
    let sized = unsafe {
        RegGetValueW(
            key,
            null(),
            name.as_ptr(),
            RRF_RT_REG_BINARY,
            null_mut(),
            null_mut(),
            &mut bytes,
        )
    };
    if sized != ERROR_SUCCESS || bytes == 0 || bytes > 32 * 1024 {
        unsafe {
            RegCloseKey(key);
        }
        return None;
    }
    let mut buf = vec![0u8; bytes as usize];
    let read = unsafe {
        RegGetValueW(
            key,
            null(),
            name.as_ptr(),
            RRF_RT_REG_BINARY,
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    unsafe {
        RegCloseKey(key);
    }
    if read == ERROR_SUCCESS {
        buf.truncate(bytes as usize);
        Some(buf)
    } else {
        None
    }
}

pub(crate) fn verify_client_lock(password: &str) -> bool {
    load_client_lock().is_some_and(|lock| {
        lock.enabled && hash_lock_password(&lock.salt, password) == lock.hash
    })
}

pub(crate) fn enable_client_lock(password: &str, confirm: &str) -> Result<(), String> {
    if password.chars().count() < 4 {
        return Err("锁定密码至少 4 位。".into());
    }
    if password != confirm {
        return Err("两次输入的锁定密码不一致。".into());
    }
    let salt = uuid::Uuid::new_v4().to_string();
    let mut lock = lock_file_or_default();
    if lock.hash.is_empty() {
        lock.enabled = true;
    }
    lock.hash = hash_lock_password(&salt, password);
    lock.salt = salt;
    write_client_lock(&lock)
}

pub(crate) fn disable_client_lock(password: &str) -> Result<(), String> {
    if !client_lock_configured() {
        return Err("还没有设置安全密码。".into());
    }
    let lock = lock_file_or_default();
    if hash_lock_password(&lock.salt, password) != lock.hash {
        return Err("锁定密码不正确。".into());
    }
    set_client_lock_enabled(false)
}

pub(crate) fn change_client_lock(current: &str, password: &str, confirm: &str) -> Result<(), String> {
    if !client_lock_configured() {
        return Err("还没有设置安全密码。".into());
    }
    let lock = lock_file_or_default();
    if hash_lock_password(&lock.salt, current) != lock.hash {
        return Err("当前锁定密码不正确。".into());
    }
    enable_client_lock(password, confirm)
}

fn login_skip_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("VVYC").join("login-skip.txt"))
}

pub(crate) fn load_login_skipped() -> bool {
    login_skip_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .is_some_and(|text| text.trim() == "1")
}

pub(crate) fn save_login_skipped(skipped: bool) {
    if let Some(path) = login_skip_path() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, if skipped { "1" } else { "0" });
    }
}

pub(crate) fn save_product_mode(mode: ProductMode) {
    if let Some(path) = mode_path() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, mode.as_str());
    }
}
