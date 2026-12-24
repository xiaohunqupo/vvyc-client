use std::path::PathBuf;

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
        if value.trim() == "community" {
            Self::Community
        } else {
            Self::VvRemote
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VvPane {
    Device,
    All,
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
    pub(crate) settings_unlocked: bool,
    pub(crate) client_lock_enabled: bool,
    pub(crate) lock_expanded: bool,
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
    pub(crate) account_menu_open: bool,
    pub(crate) more_menu_open: bool,
    pub(crate) more_page: Option<VvMorePage>,
    pub(crate) client_locked: bool,
    pub(crate) lock_unlocking: bool,
    pub(crate) lock_password_visible: bool,
    pub(crate) client_lock_draft: String,
    pub(crate) lock_setup_open: bool,
    pub(crate) lock_error: String,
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
            settings_unlocked: !client_lock_enabled(),
            client_lock_enabled: client_lock_enabled(),
            lock_expanded: false,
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
            account_menu_open: false,
            more_menu_open: false,
            more_page: None,
            client_locked: client_lock_enabled(),
            lock_unlocking: false,
            lock_password_visible: false,
            client_lock_draft: String::new(),
            lock_setup_open: false,
            lock_error: String::new(),
        }
    }

    pub(crate) fn select_device(&mut self, id: impl Into<String>) {
        self.selected_id = id.into();
        self.pane = VvPane::Device;
        self.user_picked = true;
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
}

fn mode_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("VVYC").join("ui-mode.txt"))
}

pub(crate) fn load_product_mode() -> ProductMode {
    mode_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map(|text| ProductMode::parse(&text))
        .unwrap_or(ProductMode::VvRemote)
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

#[derive(serde::Serialize, serde::Deserialize)]
struct ClientLockFile {
    enabled: bool,
    salt: String,
    hash: String,
}

fn client_lock_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("VVYC").join("client-lock.json"))
}

fn load_client_lock() -> Option<ClientLockFile> {
    client_lock_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
}

pub(crate) fn client_lock_enabled() -> bool {
    load_client_lock().is_some_and(|lock| lock.enabled && !lock.hash.is_empty())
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
    let path = client_lock_path().ok_or_else(|| "无法定位本地配置目录。".to_string())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    let text = serde_json::to_string_pretty(lock).map_err(|err| err.to_string())?;
    std::fs::write(path, text).map_err(|err| err.to_string())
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
    write_client_lock(&ClientLockFile {
        enabled: true,
        hash: hash_lock_password(&salt, password),
        salt,
    })
}

pub(crate) fn disable_client_lock(password: &str) -> Result<(), String> {
    if !verify_client_lock(password) {
        return Err("锁定密码不正确。".into());
    }
    write_client_lock(&ClientLockFile {
        enabled: false,
        salt: String::new(),
        hash: String::new(),
    })
}

pub(crate) fn change_client_lock(current: &str, password: &str, confirm: &str) -> Result<(), String> {
    if !verify_client_lock(current) {
        return Err("当前锁定密码不正确。".into());
    }
    enable_client_lock(password, confirm)
}

pub(crate) fn save_product_mode(mode: ProductMode) {
    if let Some(path) = mode_path() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, mode.as_str());
    }
}
