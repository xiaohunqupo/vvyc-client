use dioxus::prelude::*;

use crate::matte_icons::{Icon, IconKind, VvRemoteMark};

use super::actions::{
    logout, open_piu_files, open_piu_terminal, open_settings, persist_shared_stream_flag,
    read_dom_field, select_piu_device, spawn_account_auth, spawn_account_sync,
    spawn_assist_connect, spawn_enable_assist_invite, spawn_piu_discover, spawn_piu_save,
    spawn_publish_self, spawn_reveal_host_password, spawn_refresh_network, spawn_rotate_assist_code,
    spawn_rotate_piu_invite, spawn_save_client_port, spawn_save_engine_network,
    spawn_save_host_port, spawn_save_rendezvous, spawn_set_assist_access, spawn_set_lan_stealth,
    spawn_set_host_password, spawn_set_public_access, spawn_shared_autostart,
    spawn_vv_action, switch_product_mode,
};
use super::state::{piu_device_id, piu_target, AssistShareMode, ProductMode, VvIntent, VvPane, VvSettingsTab};
use super::super::state::MatteUiState;

#[component]
pub(crate) fn ModeSwitch(state: Signal<MatteUiState>) -> Element {
    let mode = state.read().vv.product_mode;
    rsx! {
        div {
            class: "v6-mode-seg",
            role: "tablist",
            "aria-label": "在 VV远程 和 PiuLink 之间切换",
            onmousedown: move |e| e.stop_propagation(),
            ondoubleclick: move |e| e.stop_propagation(),
            button {
                r#type: "button",
                class: if mode == ProductMode::VvRemote { "is-active" } else { "" },
                role: "tab",
                "aria-selected": mode == ProductMode::VvRemote,
                onclick: move |_| switch_product_mode(state, ProductMode::VvRemote),
                "VV远程"
            }
            button {
                r#type: "button",
                class: if mode == ProductMode::Community { "is-active" } else { "" },
                role: "tab",
                "aria-selected": mode == ProductMode::Community,
                onclick: move |_| switch_product_mode(state, ProductMode::Community),
                "PiuLink"
            }
        }
    }
}

#[component]
pub(crate) fn VvRemoteHome(mut state: Signal<MatteUiState>) -> Element {
    let s = state.read();
    let logged_in = s.vv.logged_in;
    let busy = s.vv.busy || s.busy || s.connecting;
    let email = s.vv.email.clone();
    let password = s.vv.password.clone();
    let server = s.vv.server.clone();
    let status = s.vv.status.clone();
    let local_registered_id = crate::vvyc::local_registered_host_id();
    let hosts = s
        .vv
        .cloud_hosts
        .iter()
        .filter(|host| local_registered_id.as_deref() != Some(host.id.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    let selected_id = s.vv.selected_id.clone();
    let pane = s.vv.pane;
    let devices_open = s.vv.devices_open;
    let piulink_open = s.vv.piulink_open;
    let assist_open = s.vv.assist_open;
    let assist_input = s.vv.assist_input.clone();
    let local_device_code = crate::vvyc::format_device_code(&s.vv.local_device_code);
    let local_assist_code = s.vv.local_assist_code.clone();
    let assist_code_visible = s.vv.assist_code_visible;
    let partner_id = s.vv.partner_id.clone();
    let partner_code = s.vv.partner_code.clone();
    let assist_share = s.vv.assist_share;
    let assist_access = s.vv.assist_access;
    let lan_stealth = s.vv.lan_stealth;
    let favorites = s.vv.favorites.clone();
    let selected_favorite = s.vv.is_favorite(&selected_id);
    let selected_host = s.vv.selected_host().cloned();
    let piu_devices = s.devices.clone();
    let discovered = s.discovered.clone();
    let selected_piu = piu_target(&selected_id).and_then(|target| {
        piu_devices
            .iter()
            .chain(discovered.iter())
            .find(|device| device.target() == target || device.address == target)
            .cloned()
    });
    let local_name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "本机".to_string());
    let local_ready = s.local_host.ready;
    let local_link = s.local_host.link.as_ref().map(|link| link.to_string());
    let local_installed = s.local_host.installed;
    let has_password = s.local_host.has_password;
    let public_enabled = s.local_host.public_enabled;
    let settings_tab = s.vv.settings_tab;
    let settings_unlocked = s.vv.settings_unlocked;
    let client_lock_enabled = s.vv.client_lock_enabled;
    let lock_expanded = s.vv.lock_expanded;
    let lock_password = s.vv.lock_password.clone();
    let lock_password_confirm = s.vv.lock_password_confirm.clone();
    let lock_current = s.vv.lock_current.clone();
    let host_password_current = s.vv.host_password_current.clone();
    let host_password_new = s.vv.host_password_new.clone();
    let revealed_password = s.vv.revealed_password.clone();
    let auto_start = if local_installed {
        s.local_host.auto_start
    } else {
        crate::settings::client_autostart_enabled()
    };
    let host_busy = s.local_host_busy;
    let share_clipboard = s.draft_settings.share_clipboard;
    let virtual_file_drag = s.draft_settings.extras.virtual_file_drag;
    let file_inbox = if s.host_file_inbox_dirty || !s.host_file_inbox_input.is_empty() {
        s.host_file_inbox_input.clone()
    } else if !s.local_host.file_inbox.is_empty() {
        s.local_host.file_inbox.clone()
    } else {
        crate::settings::load_shared_file_inbox()
    };
    let file_inbox_error = s.host_file_inbox_error.clone();
    let inbox_editing = s.host_file_inbox_dirty;
    let general = crate::settings::load_general_prefs();
    let addresses = s.local_host.addresses.clone();
    let tailscale_ready = s.local_host.tailscale_ready;
    let tailscale_ip = s.local_host.tailscale_ip.clone();
    let host_port = s.local_host.host_port;
    let host_port_custom = s.host_port_custom_enabled;
    let host_port_input = s.host_port_input.clone();
    let host_port_error = s.host_port_error.clone();
    let custom_port_enabled = s.custom_port_enabled;
    let custom_port_input = s.custom_port_input.clone();
    let custom_port_error = s.custom_port_error.clone();
    let rendezvous_input = s.rendezvous_servers_input.clone();
    let rendezvous_error = s.rendezvous_servers_error.clone();
    let rendezvous_feedback = s.rendezvous_servers_feedback.clone();
    let upnp = s.host_engine_cfg.upnp;
    let fec_input = s.host_engine_fec_input.clone();
    let ping_input = s.host_engine_ping_input.clone();
    let engine_error = s.host_engine_error.clone();
    let connecting = s.connecting;
    let connection_text = s.connection_text.clone();
    let error = s.error.clone();
    drop(s);

    rsx! {
        div { class: if logged_in { "vv-shell is-app" } else { "vv-shell" },
            if !logged_in {
                section { class: "vv-login-card",
                    div { class: "vv-login-brand",
                        VvRemoteMark { size: 42 }
                        h1 { "登录 VV远程" }
                        p { "登录后可查看账号下的电脑。局域网直连请切换到 PiuLink。" }
                    }
                    label { "账号服务器" }
                    input {
                        id: "vvyc-account-server",
                        class: "vv-field",
                        value: "{server}",
                        disabled: busy,
                        oninput: move |e| state.write().vv.server = e.value(),
                        onchange: move |e| state.write().vv.server = e.value(),
                    }
                    label { "邮箱" }
                    input {
                        id: "vvyc-account-email",
                        class: "vv-field",
                        r#type: "email",
                        value: "{email}",
                        disabled: busy,
                        oninput: move |e| state.write().vv.email = e.value(),
                        onchange: move |e| state.write().vv.email = e.value(),
                    }
                    label { "密码" }
                    input {
                        id: "vvyc-account-password",
                        class: "vv-field",
                        r#type: "password",
                        value: "{password}",
                        disabled: busy,
                        oninput: move |e| state.write().vv.password = e.value(),
                        onchange: move |e| state.write().vv.password = e.value(),
                    }
                    if !status.is_empty() {
                        p { class: "vv-status", "{status}" }
                    }
                    div { class: "vv-login-actions",
                        button {
                            r#type: "button",
                            class: "vv-btn vv-btn-primary",
                            disabled: busy,
                            onclick: move |_| spawn_account_auth(state, false),
                            if busy { "正在登录…" } else { "登录" }
                        }
                        button {
                            r#type: "button",
                            class: "vv-btn",
                            disabled: busy,
                            onclick: move |_| spawn_account_auth(state, true),
                            "注册"
                        }
                    }
                }
            } else {
                div { class: "vv-app",
                    aside { class: "vv-side",
                        div { class: "vv-side-scroll",
                            div { class: "vv-side-head",
                                button {
                                    r#type: "button",
                                    class: "vv-side-group",
                                    onclick: move |_| {
                                        let mut st = state.write();
                                        st.vv.devices_open = !st.vv.devices_open;
                                    },
                                    Icon { kind: IconKind::Monitor, size: 16 }
                                    strong { "vv远程设备" }
                                    Icon { kind: if devices_open { IconKind::ChevronDown } else { IconKind::ChevronRight }, size: 14 }
                                }
                                button {
                                    r#type: "button",
                                    class: "vv-icon-btn",
                                    title: "刷新设备",
                                    disabled: busy,
                                    onclick: move |_| spawn_account_sync(state),
                                    Icon { kind: IconKind::RefreshCw, size: 14 }
                                }
                            }
                            if devices_open {
                                button {
                                    r#type: "button",
                                    class: if pane == VvPane::Device && selected_id == "local" { "vv-side-item is-child is-active" } else { "vv-side-item is-child" },
                                    onclick: move |_| state.write().vv.select_device("local"),
                                    Icon { kind: IconKind::Monitor, size: 16 }
                                    span { "{local_name}" }
                                }
                                for host in hosts.clone() {
                                    {
                                        let host_id_click = host.id.clone();
                                        let name = host.name.clone();
                                        let active = pane == VvPane::Device && selected_id == host.id;
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                class: if active { "vv-side-item is-child is-active" } else { "vv-side-item is-child" },
                                                onclick: move |_| state.write().vv.select_device(host_id_click.clone()),
                                                Icon { kind: IconKind::Monitor, size: 16 }
                                                span { "{name}" }
                                                if host.online {
                                                    i { class: "vv-dot is-on" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            div { class: "vv-side-head",
                                button {
                                    r#type: "button",
                                    class: "vv-side-group",
                                    onclick: move |_| {
                                        let mut st = state.write();
                                        st.vv.piulink_open = !st.vv.piulink_open;
                                    },
                                    Icon { kind: IconKind::Link2, size: 16 }
                                    strong { "piulink设备" }
                                    Icon { kind: if piulink_open { IconKind::ChevronDown } else { IconKind::ChevronRight }, size: 14 }
                                }
                                button {
                                    r#type: "button",
                                    class: "vv-icon-btn",
                                    title: "搜索局域网",
                                    disabled: busy,
                                    onclick: move |_| spawn_piu_discover(state),
                                    Icon { kind: IconKind::RefreshCw, size: 14 }
                                }
                            }
                            if piulink_open {
                                if piu_devices.is_empty() && discovered.is_empty() {
                                    p { class: "vv-side-empty", "还没有 PiuLink 设备" }
                                }
                                for device in piu_devices.clone() {
                                    {
                                        let target = device.target().to_string();
                                        let id = piu_device_id(&target);
                                        let name = device.name.clone();
                                        let active = pane == VvPane::Device && selected_id == id;
                                        let click_target = target.clone();
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                class: if active { "vv-side-item is-child is-active" } else { "vv-side-item is-child" },
                                                onclick: move |_| select_piu_device(state, click_target.clone()),
                                                Icon { kind: IconKind::Link2, size: 16 }
                                                span { "{name}" }
                                            }
                                        }
                                    }
                                }
                                for device in discovered.clone() {
                                    {
                                        let already = piu_devices.iter().any(|saved| {
                                            saved.address == device.address || saved.target() == device.target()
                                        });
                                        let target = device.address.clone();
                                        let name = if device.name.trim().is_empty() {
                                            device.address.clone()
                                        } else {
                                            device.name.clone()
                                        };
                                        let id = piu_device_id(&target);
                                        let active = pane == VvPane::Device && selected_id == id;
                                        rsx! {
                                            if !already {
                                                button {
                                                    r#type: "button",
                                                    class: if active { "vv-side-item is-child is-active" } else { "vv-side-item is-child" },
                                                    onclick: move |_| spawn_piu_save(state, name.clone(), target.clone(), false),
                                                    Icon { kind: IconKind::Radar, size: 16 }
                                                    span { "{name}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            button {
                                r#type: "button",
                                class: if pane == VvPane::All { "vv-side-item is-active" } else { "vv-side-item" },
                                onclick: move |_| state.write().vv.pane = VvPane::All,
                                Icon { kind: IconKind::LayoutGrid, size: 16 }
                                span { "全部设备" }
                            }
                            div { class: "vv-side-head",
                                button {
                                    r#type: "button",
                                    class: "vv-side-group",
                                    onclick: move |_| {
                                        let mut st = state.write();
                                        st.vv.assist_open = !st.vv.assist_open;
                                    },
                                    Icon { kind: IconKind::Monitor, size: 16 }
                                    strong { "远程协助" }
                                    Icon { kind: if assist_open { IconKind::ChevronDown } else { IconKind::ChevronRight }, size: 14 }
                                }
                            }
                            if assist_open {
                                button {
                                    r#type: "button",
                                    class: if pane == VvPane::Assist { "vv-side-item is-child is-active" } else { "vv-side-item is-child" },
                                    onclick: move |_| {
                                        state.write().vv.pane = VvPane::Assist;
                                        spawn_publish_self(state);
                                    },
                                    Icon { kind: IconKind::Link2, size: 16 }
                                    span { "开始协助" }
                                }
                                button {
                                    r#type: "button",
                                    class: if pane == VvPane::Favorites { "vv-side-item is-child is-active" } else { "vv-side-item is-child" },
                                    onclick: move |_| state.write().vv.pane = VvPane::Favorites,
                                    Icon { kind: IconKind::Star, size: 16 }
                                    span { "收藏设备" }
                                }
                            }
                        }
                        div { class: "vv-side-foot",
                            button {
                                r#type: "button",
                                class: if pane == VvPane::Settings { "vv-side-item is-active" } else { "vv-side-item" },
                                onclick: move |_| open_settings(state),
                                Icon { kind: IconKind::Settings2, size: 16 }
                                span { "设置" }
                            }
                        }
                    }
                    section { class: "vv-main",
                        if connecting {
                            p { class: "vv-banner",
                                if connection_text.is_empty() { "正在连接…" } else { "{connection_text}" }
                            }
                        }
                        if !error.is_empty() {
                            p { class: "vv-banner is-error", "{error}" }
                        } else if !status.is_empty() && !status.starts_with("已同步") && !status.starts_with("已登录") {
                            p { class: "vv-banner", "{status}" }
                        }
                        if pane == VvPane::Settings {
                            if client_lock_enabled && !settings_unlocked {
                                VvSettingsUnlock { state, lock_current }
                            } else if settings_tab == VvSettingsTab::Keyboard {
                                VvKeyboardSettings { state }
                            } else if settings_tab == VvSettingsTab::Network {
                                VvNetworkSettings {
                                    state,
                                    busy: busy || host_busy,
                                    local_ready,
                                    public_enabled,
                                    addresses,
                                    tailscale_ready,
                                    tailscale_ip,
                                    host_port,
                                    host_port_custom,
                                    host_port_input,
                                    host_port_error,
                                    custom_port_enabled,
                                    custom_port_input,
                                    custom_port_error,
                                    rendezvous_input,
                                    rendezvous_error,
                                    rendezvous_feedback,
                                    upnp,
                                    fec_input,
                                    ping_input,
                                    engine_error,
                                }
                            } else if settings_tab == VvSettingsTab::Security {
                                VvSecuritySettings {
                                    state,
                                    busy: busy || host_busy,
                                    local_installed,
                                    local_ready,
                                    assist_enabled: assist_access,
                                    has_password,
                                    public_enabled,
                                    share_clipboard,
                                    virtual_file_drag,
                                    client_lock_enabled,
                                    lock_expanded,
                                    lock_password,
                                    lock_password_confirm,
                                    lock_current,
                                    host_password_current,
                                    host_password_new,
                                    revealed_password,
                                }
                            } else {
                                VvGeneralSettings {
                                    state,
                                    email,
                                    server,
                                    busy: busy || host_busy,
                                    auto_start,
                                    prevent_sleep: general.prevent_sleep,
                                    auto_update: general.auto_update,
                                    close_to_tray: general.close_to_tray,
                                    share_clipboard,
                                    virtual_file_drag,
                                    file_inbox,
                                    file_inbox_error,
                                    inbox_editing,
                                }
                            }
                        } else if pane == VvPane::All {
                            div { class: "vv-all",
                                h1 { "全部设备" }
                                div { class: "vv-all-grid",
                                    button {
                                        r#type: "button",
                                        class: "vv-all-card",
                                        onclick: move |_| state.write().vv.select_device("local"),
                                        Icon { kind: IconKind::Monitor, size: 22 }
                                        strong { "{local_name}" }
                                        small { if local_ready { "本机 · 可被远程" } else { "本机接收组件未就绪" } }
                                    }
                                    for host in hosts.clone() {
                                        {
                                            let host_id = host.id.clone();
                                            let name = host.name.clone();
                                            let detail = host_detail(&host);
                                            rsx! {
                                                button {
                                                    r#type: "button",
                                                    class: "vv-all-card",
                                                    onclick: move |_| state.write().vv.select_device(host_id.clone()),
                                                    Icon { kind: IconKind::Monitor, size: 22 }
                                                    strong { "{name}" }
                                                    small { "{detail}" }
                                                }
                                            }
                                        }
                                    }
                                    for device in piu_devices.clone() {
                                        {
                                            let target = device.target().to_string();
                                            let name = device.name.clone();
                                            let address = device.address.clone();
                                            rsx! {
                                                button {
                                                    r#type: "button",
                                                    class: "vv-all-card",
                                                    onclick: move |_| select_piu_device(state, target.clone()),
                                                    Icon { kind: IconKind::Link2, size: 22 }
                                                    strong { "{name}" }
                                                    small { "PiuLink · {address}" }
                                                }
                                            }
                                        }
                                    }
                                }
                                if hosts.is_empty() && piu_devices.is_empty() {
                                    p { class: "vv-muted", "还没有上报的电脑。在被控端运行 vvyc-agent 后会出现在这里。" }
                                }
                            }
                        } else if pane == VvPane::Assist {
                            {
                                let share_text = if local_device_code.is_empty() {
                                    String::new()
                                } else {
                                    format!(
                                        "VV远程协助\n设备ID: {local_device_code}\n验证码: {local_assist_code}"
                                    )
                                };
                                let qr_svg = local_link
                                    .as_deref()
                                    .and_then(|link| crate::matte_ui::window::qr_svg_markup_sized(link, 148));
                                let primary_ip = addresses.first().cloned().unwrap_or_default();
                                let piu_status = if !local_installed {
                                    "本机接收组件未就绪".to_string()
                                } else if local_link.is_some() {
                                    if primary_ip.is_empty() {
                                        "邀请已开启".to_string()
                                    } else {
                                        format!("邀请已开启 · {primary_ip}")
                                    }
                                } else if local_ready {
                                    "被控服务就绪 · 邀请未开启".to_string()
                                } else {
                                    "本机接收组件未就绪".to_string()
                                };
                                let shown_code = if assist_code_visible {
                                    local_assist_code.clone()
                                } else {
                                    "••••••••".to_string()
                                };
                                rsx! {
                            div { class: "vv-assist",
                                div { class: "vv-assist-title",
                                    h1 { "开始协助" }
                                    div { class: "vv-assist-title-actions",
                                        if assist_access {
                                            label { class: "vv-assist-toggle",
                                                span { "局域网隐身" }
                                                input {
                                                    class: "vv-switch",
                                                    r#type: "checkbox",
                                                    checked: lan_stealth,
                                                    onchange: move |e| spawn_set_lan_stealth(state, e.checked()),
                                                }
                                            }
                                        }
                                        label { class: "vv-assist-toggle",
                                            span { "允许他人远程协助" }
                                            input {
                                                class: "vv-switch",
                                                r#type: "checkbox",
                                                disabled: host_busy,
                                                checked: assist_access,
                                                onchange: move |e| spawn_set_assist_access(state, e.checked()),
                                            }
                                        }
                                    }
                                }
                                div { class: "vv-assist-toolbar",
                                    div {
                                        class: "vv-assist-seg",
                                        role: "tablist",
                                        "aria-label": "在 VV远程 和 PiuLink 之间切换协助方式",
                                        button {
                                            r#type: "button",
                                            class: if assist_share == AssistShareMode::VvRemote { "is-active" } else { "" },
                                            role: "tab",
                                            "aria-selected": assist_share == AssistShareMode::VvRemote,
                                            onclick: move |_| state.write().vv.assist_share = AssistShareMode::VvRemote,
                                            "VV远程"
                                        }
                                        button {
                                            r#type: "button",
                                            class: if assist_share == AssistShareMode::PiuLink { "is-active" } else { "" },
                                            role: "tab",
                                            "aria-selected": assist_share == AssistShareMode::PiuLink,
                                            onclick: move |_| state.write().vv.assist_share = AssistShareMode::PiuLink,
                                            "PiuLink"
                                        }
                                    }
                                }
                                p { class: "vv-muted",
                                    if assist_share == AssistShareMode::VvRemote {
                                        "把本机设备 ID 和临时验证码发给对方，或输入对方的设备 ID 和验证码进行连接。"
                                    } else {
                                        "对方可用 PiuLink 扫描二维码或打开邀请链接；也可以粘贴对方的邀请链接来连接。"
                                    }
                                }
                                div { class: "vv-set-card",
                                    if assist_share == AssistShareMode::VvRemote {
                                        div { class: "vv-assist-block",
                                            div { class: "vv-assist-head",
                                                strong { "本设备" }
                                            }
                                            if !assist_access {
                                                p { class: "vv-muted", "开启「允许他人远程协助」后，显示本机设备 ID 和临时验证码。" }
                                            } else {
                                            p { class: "vv-assist-kicker", "VV远程 · 本设备 ID" }
                                            if local_device_code.is_empty() {
                                                p { class: "vv-device-code is-pending", "正在分配设备 ID…" }
                                            } else {
                                                p { class: "vv-device-code", "{local_device_code}" }
                                            }
                                            div { class: "vv-code-row",
                                                div {
                                                    small { "验证方式：仅使用临时验证码" }
                                                    strong { class: "vv-assist-code", "{shown_code}" }
                                                }
                                                div { class: "vv-assist-actions",
                                                    button {
                                                        r#type: "button",
                                                        class: "vv-btn",
                                                        onclick: move |_| {
                                                            let mut st = state.write();
                                                            st.vv.assist_code_visible = !st.vv.assist_code_visible;
                                                        },
                                                        if assist_code_visible { "隐藏" } else { "显示" }
                                                    }
                                                    button {
                                                        r#type: "button",
                                                        class: "vv-icon-btn",
                                                        title: "刷新验证码",
                                                        onclick: move |_| spawn_rotate_assist_code(state),
                                                        Icon { kind: IconKind::RefreshCw, size: 16 }
                                                    }
                                                    button {
                                                        r#type: "button",
                                                        class: "vv-btn vv-btn-primary",
                                                        disabled: share_text.is_empty(),
                                                        onclick: move |_| {
                                                            if super::super::actions::copy_text(&share_text) {
                                                                state.write().vv.status = "已复制本机设备 ID 和验证码。".into();
                                                            } else {
                                                                state.write().vv.status = "复制失败。".into();
                                                            }
                                                        },
                                                        "复制并分享"
                                                    }
                                                }
                                            }
                                            }
                                        }
                                        div { class: "vv-assist-block",
                                            strong { "远控伙伴设备" }
                                            p { class: "vv-muted", "输入对方 VV远程 的设备 ID 和临时验证码。" }
                                            div { class: "vv-partner-row",
                                                input {
                                                    class: "vv-field",
                                                    placeholder: "伙伴的设备 ID",
                                                    value: "{partner_id}",
                                                    disabled: busy,
                                                    oninput: move |e| state.write().vv.partner_id = e.value(),
                                                }
                                                input {
                                                    class: "vv-field",
                                                    placeholder: "临时验证码",
                                                    value: "{partner_code}",
                                                    disabled: busy,
                                                    oninput: move |e| state.write().vv.partner_code = e.value(),
                                                }
                                                button {
                                                    r#type: "button",
                                                    class: "vv-btn vv-btn-primary",
                                                    disabled: busy,
                                                    onclick: move |_| spawn_assist_connect(state),
                                                    "连接"
                                                }
                                            }
                                        }
                                    } else {
                                        div { class: "vv-assist-block",
                                            div { class: "vv-assist-head",
                                                strong { "PiuLink 连接" }
                                            }
                                            if !assist_access {
                                                p { class: "vv-muted", "开启「允许他人远程协助」后，显示邀请二维码和链接。" }
                                            } else {
                                            p { class: "vv-muted", "对方可用 PiuLink 扫描二维码，或打开邀请链接连接这台电脑。" }
                                            div { class: "vv-piu-share",
                                                if let Some(svg) = qr_svg.as_ref() {
                                                    div { class: "vv-qr-frame", dangerous_inner_html: "{svg}" }
                                                } else {
                                                    div { class: "vv-qr-wait",
                                                        Icon { kind: IconKind::QrCode, size: 28 }
                                                        span {
                                                            if local_installed {
                                                                "开启邀请后显示二维码"
                                                            } else {
                                                                "本机接收组件未就绪"
                                                            }
                                                        }
                                                    }
                                                }
                                                div { class: "vv-piu-share-copy",
                                                    strong { "{local_name}" }
                                                    p { class: "vv-muted", "{piu_status}" }
                                                    if let Some(link) = local_link.clone() {
                                                        p { class: "vv-invite", "{link}" }
                                                    }
                                                    div { class: "vv-assist-actions",
                                                        if let Some(link) = local_link.clone() {
                                                            button {
                                                                r#type: "button",
                                                                class: "vv-btn vv-btn-primary",
                                                                onclick: move |_| {
                                                                    if super::super::actions::copy_text(&link) {
                                                                        state.write().vv.status = "已复制 PiuLink 邀请链接。".into();
                                                                    } else {
                                                                        state.write().vv.status = "复制失败。".into();
                                                                    }
                                                                },
                                                                Icon { kind: IconKind::Copy, size: 15 }
                                                                "复制邀请链接"
                                                            }
                                                        } else {
                                                            button {
                                                                r#type: "button",
                                                                class: "vv-btn vv-btn-primary",
                                                                disabled: host_busy || !local_installed,
                                                                onclick: move |_| spawn_enable_assist_invite(state),
                                                                "生成邀请二维码"
                                                            }
                                                        }
                                                        button {
                                                            r#type: "button",
                                                            class: "vv-btn",
                                                            disabled: host_busy || !local_installed,
                                                            onclick: move |_| spawn_rotate_piu_invite(state),
                                                            Icon { kind: IconKind::RefreshCw, size: 15 }
                                                            "刷新"
                                                        }
                                                    }
                                                }
                                            }
                                            }
                                        }
                                        div { class: "vv-assist-block",
                                            strong { "用 PiuLink 协助其他电脑" }
                                            textarea {
                                                class: "vv-field vv-assist-input",
                                                placeholder: "粘贴邀请链接，或输入 IP / 主机名",
                                                value: "{assist_input}",
                                                disabled: busy,
                                                oninput: move |e| state.write().vv.assist_input = e.value(),
                                            }
                                            div { class: "vv-assist-actions",
                                                button {
                                                    r#type: "button",
                                                    class: "vv-btn",
                                                    disabled: busy,
                                                    onclick: move |_| {
                                                        if let Some(text) = super::super::actions::read_clipboard_text() {
                                                            state.write().vv.assist_input = text;
                                                        }
                                                    },
                                                    "从剪贴板粘贴"
                                                }
                                                button {
                                                    r#type: "button",
                                                    class: "vv-btn vv-btn-primary",
                                                    disabled: busy,
                                                    onclick: move |_| {
                                                        let input = state.read().vv.assist_input.clone();
                                                        spawn_piu_save(state, String::new(), input, true);
                                                    },
                                                    "保存并连接"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                                }
                            }
                        } else if pane == VvPane::Favorites {
                            div { class: "vv-all",
                                h1 { "收藏设备" }
                                div { class: "vv-all-grid",
                                    for fav_id in favorites.clone() {
                                        {
                                            let item = favorite_card(&fav_id, &local_name, &hosts, &piu_devices);
                                            rsx! {
                                                if let Some((name, detail, kind)) = item {
                                                    button {
                                                        r#type: "button",
                                                        class: "vv-all-card",
                                                        onclick: move |_| open_favorite(state, fav_id.clone()),
                                                        Icon { kind, size: 22 }
                                                        strong { "{name}" }
                                                        small { "{detail}" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                if favorites.is_empty() {
                                    p { class: "vv-muted", "还没有收藏。打开设备后点星标即可加入。" }
                                }
                            }
                        } else if selected_id == "local" {
                            div { class: "vv-stage",
                                div { class: "vv-stage-head",
                                    span { class: "vv-pill", "本机" }
                                    h1 { "{local_name}" }
                                }
                                div { class: "vv-preview is-local",
                                    div { class: "vv-preview-copy",
                                        Icon { kind: IconKind::Monitor, size: 42 }
                                        strong { if local_ready { "本机接收组件已就绪" } else { "本机接收组件未就绪" } }
                                        p { "这是当前电脑。远程控制其他设备时，从左侧列表选择即可。" }
                                    }
                                }
                            }
                        } else if let Some(host) = selected_host {
                            {
                                let online = host.online;
                                let name = host.name.clone();
                                let detail = host_detail(&host);
                                let host_control = host.clone();
                                let host_view = host.clone();
                                let host_files = host.clone();
                                let host_term = host.clone();
                                let host_quick = host.clone();
                                rsx! {
                                    div { class: "vv-stage",
                                        div { class: "vv-stage-head",
                                            span { class: if online { "vv-pill is-on" } else { "vv-pill" },
                                                if online { "在线" } else { "离线" }
                                            }
                                            h1 { "{name}" }
                                            button {
                                                r#type: "button",
                                                class: if selected_favorite { "vv-icon-btn is-fav" } else { "vv-icon-btn" },
                                                title: if selected_favorite { "取消收藏" } else { "收藏设备" },
                                                onclick: move |_| {
                                                    let id = state.read().vv.selected_id.clone();
                                                    state.write().vv.toggle_favorite(&id);
                                                },
                                                Icon { kind: IconKind::Star, size: 16, filled: selected_favorite }
                                            }
                                        }
                                        button {
                                            r#type: "button",
                                            class: if online { "vv-preview" } else { "vv-preview is-offline" },
                                            disabled: busy || !online,
                                            onclick: move |_| spawn_vv_action(state, host_control.clone(), VvIntent::Control),
                                            div { class: "vv-preview-copy",
                                                strong { if online { "点击开始远程控制" } else { "设备当前离线" } }
                                                p {
                                                    if online {
                                                        "{detail}"
                                                    } else {
                                                        "确认被控端已运行 vvyc-agent 后再刷新。"
                                                    }
                                                }
                                            }
                                        }
                                        div { class: "vv-actions",
                                            button {
                                                r#type: "button",
                                                class: "vv-action",
                                                disabled: busy || !online,
                                                onclick: move |_| spawn_vv_action(state, host_files.clone(), VvIntent::Files),
                                                Icon { kind: IconKind::Folder, size: 16 }
                                                span { "文件传输" }
                                            }
                                            button {
                                                r#type: "button",
                                                class: "vv-action",
                                                disabled: busy || !online,
                                                onclick: move |_| spawn_vv_action(state, host_view.clone(), VvIntent::View),
                                                Icon { kind: IconKind::Monitor, size: 16 }
                                                span { "观看模式" }
                                            }
                                            button {
                                                r#type: "button",
                                                class: "vv-action",
                                                disabled: busy || !online,
                                                onclick: move |_| spawn_vv_action(state, host_term.clone(), VvIntent::Terminal),
                                                Icon { kind: IconKind::Terminal, size: 16 }
                                                span { "终端" }
                                            }
                                        }
                                        div { class: "vv-quick",
                                            h2 { "快速启动" }
                                            button {
                                                r#type: "button",
                                                class: "vv-quick-card",
                                                disabled: busy || !online,
                                                onclick: move |_| spawn_vv_action(state, host_quick.clone(), VvIntent::Control),
                                                Icon { kind: IconKind::ArrowRight, size: 22 }
                                                span { "远程控制" }
                                            }
                                        }
                                    }
                                }
                            }
                        } else if let Some(device) = selected_piu {
                            {
                                let name = device.name.clone();
                                let address = device.address.clone();
                                let target = device.target().to_string();
                                let saved = piu_devices.iter().any(|item| item.target() == target || item.address == address);
                                let control_target = target.clone();
                                let files_target = target.clone();
                                let term_target = target.clone();
                                let save_name = name.clone();
                                let save_address = address.clone();
                                rsx! {
                                    div { class: "vv-stage",
                                        div { class: "vv-stage-head",
                                            span { class: "vv-pill", "PiuLink" }
                                            h1 { "{name}" }
                                            button {
                                                r#type: "button",
                                                class: if selected_favorite { "vv-icon-btn is-fav" } else { "vv-icon-btn" },
                                                title: if selected_favorite { "取消收藏" } else { "收藏设备" },
                                                onclick: move |_| {
                                                    let id = state.read().vv.selected_id.clone();
                                                    state.write().vv.toggle_favorite(&id);
                                                },
                                                Icon { kind: IconKind::Star, size: 16, filled: selected_favorite }
                                            }
                                        }
                                        button {
                                            r#type: "button",
                                            class: "vv-preview",
                                            disabled: busy,
                                            onclick: move |_| {
                                                if saved {
                                                    super::super::actions::start_stream(state, control_target.clone(), "Desktop".to_string(), None, None);
                                                } else {
                                                    spawn_piu_save(state, save_name.clone(), save_address.clone(), true);
                                                }
                                            },
                                            div { class: "vv-preview-copy",
                                                strong { "点击开始远程控制" }
                                                p { "{address}" }
                                            }
                                        }
                                        div { class: "vv-actions",
                                            button {
                                                r#type: "button",
                                                class: "vv-action",
                                                disabled: busy || !saved,
                                                onclick: move |_| open_piu_files(state, files_target.clone()),
                                                Icon { kind: IconKind::Folder, size: 16 }
                                                span { "文件传输" }
                                            }
                                            button {
                                                r#type: "button",
                                                class: "vv-action",
                                                disabled: busy || !saved,
                                                onclick: move |_| open_piu_terminal(state, term_target.clone()),
                                                Icon { kind: IconKind::Terminal, size: 16 }
                                                span { "终端" }
                                            }
                                        }
                                        div { class: "vv-quick",
                                            h2 { "快速启动" }
                                            button {
                                                r#type: "button",
                                                class: "vv-quick-card",
                                                disabled: busy,
                                                onclick: move |_| {
                                                    let target = state.read().vv.selected_id.clone();
                                                    if let Some(piu) = piu_target(&target) {
                                                        super::super::actions::start_stream(state, piu.to_string(), "Desktop".to_string(), None, None);
                                                    }
                                                },
                                                Icon { kind: IconKind::ArrowRight, size: 22 }
                                                span { "远程控制" }
                                            }
                                        }
                                    }
                                }
                            }
                        } else if piu_target(&selected_id).is_some() {
                            div { class: "vv-stage",
                                div { class: "vv-stage-head",
                                    span { class: "vv-pill", "PiuLink" }
                                    h1 { "设备已不在列表" }
                                }
                                p { class: "vv-muted", "这台 PiuLink 设备已不在本机列表中。可重新搜索局域网，或在开始协助里粘贴地址。" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn VvGeneralSettings(
    mut state: Signal<MatteUiState>,
    email: String,
    server: String,
    busy: bool,
    auto_start: bool,
    prevent_sleep: bool,
    auto_update: bool,
    close_to_tray: bool,
    share_clipboard: bool,
    virtual_file_drag: bool,
    file_inbox: String,
    file_inbox_error: String,
    inbox_editing: bool,
) -> Element {
    rsx! {
        div { class: "vv-settings",
            h1 { "设置" }
            VvSettingsTabs { state, active: VvSettingsTab::General }
            div { class: "vv-set-card",
                label { class: "vv-set-row",
                    Icon { kind: IconKind::Power, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "开机自动启动" }
                    }
                    span { class: "vv-set-state", if auto_start { "开" } else { "关" } }
                    input {
                        class: "vv-switch",
                        r#type: "checkbox",
                        disabled: busy,
                        checked: auto_start,
                        onchange: move |e| spawn_shared_autostart(state, e.checked()),
                    }
                }
                label { class: "vv-set-row",
                    Icon { kind: IconKind::Monitor, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "防止电脑休眠" }
                        small { "休眠将导致电脑无法远程控制" }
                    }
                    span { class: "vv-set-state", if prevent_sleep { "开" } else { "关" } }
                    input {
                        class: "vv-switch",
                        r#type: "checkbox",
                        checked: prevent_sleep,
                        onchange: move |e| {
                            if let Err(err) = crate::settings::save_prevent_sleep(e.checked()) {
                                state.write().vv.status = err;
                            }
                        },
                    }
                }
                label { class: "vv-set-row",
                    Icon { kind: IconKind::RefreshCw, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "自动更新" }
                        small { "开启后会在启动时检查更新" }
                    }
                    span { class: "vv-set-state", if auto_update { "开" } else { "关" } }
                    input {
                        class: "vv-switch",
                        r#type: "checkbox",
                        checked: auto_update,
                        onchange: move |e| {
                            if let Err(err) = crate::settings::save_auto_update(e.checked()) {
                                state.write().vv.status = err;
                            }
                        },
                    }
                }
                label { class: "vv-set-row",
                    Icon { kind: IconKind::Folder, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "被控时拖拽文件显示发送浮窗" }
                        small { "开启后，可在被控时向主控端发送文件" }
                    }
                    span { class: "vv-set-state", if virtual_file_drag { "开" } else { "关" } }
                    input {
                        class: "vv-switch",
                        r#type: "checkbox",
                        checked: virtual_file_drag,
                        onchange: move |e| {
                            if let Err(err) = persist_shared_stream_flag(state, |stgs| {
                                stgs.extras.virtual_file_drag = e.checked();
                            }) {
                                state.write().vv.status = err;
                            }
                        },
                    }
                }
                label { class: "vv-set-row",
                    Icon { kind: IconKind::ClipboardPaste, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "远程协助剪贴板识别" }
                        small { "开启后，远程会话会同步文本剪贴板" }
                    }
                    span { class: "vv-set-state", if share_clipboard { "开" } else { "关" } }
                    input {
                        class: "vv-switch",
                        r#type: "checkbox",
                        checked: share_clipboard,
                        onchange: move |e| {
                            if let Err(err) = persist_shared_stream_flag(state, |stgs| {
                                stgs.share_clipboard = e.checked();
                            }) {
                                state.write().vv.status = err;
                            }
                        },
                    }
                }
                div { class: "vv-set-row is-stack",
                    Icon { kind: IconKind::Folder, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "移动设备传输文件存储路径" }
                        if inbox_editing {
                            input {
                                class: "vv-field",
                                value: "{file_inbox}",
                                oninput: move |e| {
                                    let mut st = state.write();
                                    st.host_file_inbox_input = e.value();
                                    st.host_file_inbox_dirty = true;
                                    st.host_file_inbox_error.clear();
                                },
                            }
                        } else {
                            small { "{file_inbox}" }
                        }
                        if !file_inbox_error.is_empty() {
                            small { class: "vv-set-error", "{file_inbox_error}" }
                        }
                    }
                    button {
                        r#type: "button",
                        class: "vv-icon-btn",
                        title: if inbox_editing { "保存路径" } else { "修改路径" },
                        onclick: move |_| {
                            if state.read().host_file_inbox_dirty {
                                let raw = state.read().host_file_inbox_input.clone();
                                match crate::settings::save_local_file_inbox(&raw) {
                                    Ok(saved) => {
                                        let mut st = state.write();
                                        st.host_file_inbox_input = saved.clone();
                                        st.local_host.file_inbox = saved;
                                        st.host_file_inbox_dirty = false;
                                        st.host_file_inbox_error.clear();
                                    }
                                    Err(err) => state.write().host_file_inbox_error = err,
                                }
                            } else {
                                let mut st = state.write();
                                if st.host_file_inbox_input.is_empty() {
                                    st.host_file_inbox_input = if !st.local_host.file_inbox.is_empty() {
                                        st.local_host.file_inbox.clone()
                                    } else {
                                        crate::settings::load_shared_file_inbox()
                                    };
                                }
                                st.host_file_inbox_dirty = true;
                            }
                        },
                        Icon { kind: if inbox_editing { IconKind::CircleCheck } else { IconKind::Pencil }, size: 16 }
                    }
                    button {
                        r#type: "button",
                        class: "vv-icon-btn",
                        title: "选择文件夹",
                        onclick: move |_| {
                            match unsafe { crate::window::files::pick_folders(std::ptr::null_mut()) } {
                                Ok(paths) => {
                                    if let Some(path) = paths.first() {
                                        let raw = path.to_string_lossy().to_string();
                                        match crate::settings::save_local_file_inbox(&raw) {
                                            Ok(saved) => {
                                                let mut st = state.write();
                                                st.host_file_inbox_input = saved.clone();
                                                st.local_host.file_inbox = saved;
                                                st.host_file_inbox_dirty = false;
                                                st.host_file_inbox_error.clear();
                                            }
                                            Err(err) => state.write().host_file_inbox_error = err,
                                        }
                                    }
                                }
                                Err(err) => state.write().host_file_inbox_error = err,
                            }
                        },
                        Icon { kind: IconKind::Folder, size: 16 }
                    }
                    button {
                        r#type: "button",
                        class: "vv-icon-btn",
                        title: "打开文件夹",
                        onclick: move |_| {
                            let path = {
                                let st = state.read();
                                if !st.host_file_inbox_input.is_empty() {
                                    st.host_file_inbox_input.clone()
                                } else {
                                    st.local_host.file_inbox.clone()
                                }
                            };
                            if !path.is_empty() {
                                let _ = std::process::Command::new("explorer").arg(path).spawn();
                            }
                        },
                        Icon { kind: IconKind::ArrowUpRight, size: 16 }
                    }
                }
                label { class: "vv-set-row",
                    Icon { kind: IconKind::Monitor, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "关闭窗口时" }
                    }
                    select {
                        class: "vv-set-select",
                        value: if close_to_tray { "tray" } else { "exit" },
                        onchange: move |e| {
                            if let Err(err) = crate::settings::save_close_to_tray(e.value() == "tray") {
                                state.write().vv.status = err;
                            }
                        },
                        option { value: "tray", selected: close_to_tray, "隐藏至托盘" }
                        option { value: "exit", selected: !close_to_tray, "退出程序" }
                    }
                }
            }
            div { class: "vv-set-card",
                div { class: "vv-set-row",
                    Icon { kind: IconKind::KeyRound, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "账号" }
                        small { "{email}" }
                        small { "账号服务器 {server}" }
                    }
                }
                div { class: "vv-login-actions",
                    button {
                        r#type: "button",
                        class: "vv-btn",
                        disabled: busy,
                        onclick: move |_| spawn_account_sync(state),
                        if busy { "正在同步…" } else { "刷新设备" }
                    }
                    button {
                        r#type: "button",
                        class: "vv-btn",
                        onclick: move |_| logout(state),
                        "退出登录"
                    }
                }
            }
        }
    }
}

#[component]
fn VvSettingsTabs(mut state: Signal<MatteUiState>, active: VvSettingsTab) -> Element {
    rsx! {
        div { class: "vv-set-tabs",
            button {
                r#type: "button",
                class: if active == VvSettingsTab::General { "vv-set-tab is-active" } else { "vv-set-tab" },
                onclick: move |_| state.write().vv.settings_tab = VvSettingsTab::General,
                "常规"
            }
            button {
                r#type: "button",
                class: if active == VvSettingsTab::Security { "vv-set-tab is-active" } else { "vv-set-tab" },
                onclick: move |_| state.write().vv.settings_tab = VvSettingsTab::Security,
                "安全"
            }
            button {
                r#type: "button",
                class: if active == VvSettingsTab::Keyboard { "vv-set-tab is-active" } else { "vv-set-tab" },
                onclick: move |_| state.write().vv.settings_tab = VvSettingsTab::Keyboard,
                "键盘"
            }
            button {
                r#type: "button",
                class: if active == VvSettingsTab::Network { "vv-set-tab is-active" } else { "vv-set-tab" },
                onclick: move |_| state.write().vv.settings_tab = VvSettingsTab::Network,
                "网络"
            }
        }
    }
}

#[component]
fn VvSettingsUnlock(mut state: Signal<MatteUiState>, lock_current: String) -> Element {
    rsx! {
        div { class: "vv-settings",
            h1 { "设置" }
            div { class: "vv-set-card",
                div { class: "vv-set-row is-stack",
                    Icon { kind: IconKind::Shield, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "客户端已锁定" }
                        small { "输入锁定密码后才能查看和修改设置" }
                        input {
                            id: "vv-lock-unlock",
                            class: "vv-field",
                            r#type: "password",
                            placeholder: "锁定密码",
                            value: "{lock_current}",
                            oninput: move |e| state.write().vv.lock_current = e.value(),
                        }
                    }
                }
                button {
                    r#type: "button",
                    class: "vv-btn vv-btn-primary",
                    onclick: move |_| {
                        spawn(async move {
                            let fallback = state.read().vv.lock_current.clone();
                            let password = read_dom_field("vv-lock-unlock", fallback).await;
                            if super::state::verify_client_lock(&password) {
                                let mut st = state.write();
                                st.vv.settings_unlocked = true;
                                st.vv.lock_current.clear();
                                st.vv.status.clear();
                            } else {
                                state.write().vv.status = "锁定密码不正确。".into();
                            }
                        });
                    },
                    "解锁"
                }
            }
        }
    }
}

#[component]
fn VvSecuritySettings(
    mut state: Signal<MatteUiState>,
    busy: bool,
    local_installed: bool,
    local_ready: bool,
    assist_enabled: bool,
    has_password: bool,
    public_enabled: bool,
    share_clipboard: bool,
    virtual_file_drag: bool,
    client_lock_enabled: bool,
    lock_expanded: bool,
    lock_password: String,
    lock_password_confirm: String,
    lock_current: String,
    host_password_current: String,
    host_password_new: String,
    revealed_password: String,
) -> Element {
    let file_share = share_clipboard && virtual_file_drag;
    let host_ready = local_installed && local_ready;
    rsx! {
        div { class: "vv-settings",
            h1 { "设置" }
            VvSettingsTabs { state, active: VvSettingsTab::Security }
            div { class: "vv-set-card",
                label { class: "vv-set-row",
                    Icon { kind: IconKind::Link2, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "允许他人远程协助" }
                        small { "开启后，别人可用本机设备 ID 或邀请链接连接这台电脑" }
                    }
                    span { class: "vv-set-state", if assist_enabled { "开" } else { "关" } }
                    input {
                        class: "vv-switch",
                        r#type: "checkbox",
                        disabled: busy,
                        checked: assist_enabled,
                        onchange: move |e| spawn_set_assist_access(state, e.checked()),
                    }
                }
                label { class: "vv-set-row",
                    Icon { kind: IconKind::Globe, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "允许公网直连" }
                        small { "允许从其他网络发起连接请求" }
                    }
                    span { class: "vv-set-state", if public_enabled { "开" } else { "关" } }
                    input {
                        class: "vv-switch",
                        r#type: "checkbox",
                        disabled: busy || !host_ready,
                        checked: public_enabled,
                        onchange: move |e| spawn_set_public_access(state, e.checked()),
                    }
                }
                div { class: "vv-set-row is-stack",
                    Icon { kind: IconKind::KeyRound, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "远程协助连接本设备的方式" }
                        small { "通过本机邀请链接和连接密码发起远程协助" }
                        if !revealed_password.is_empty() {
                            p { class: "vv-invite", "{revealed_password}" }
                        } else if has_password {
                            p { class: "vv-muted", "连接密码已设置" }
                        } else {
                            p { class: "vv-muted", "还没有读取到连接密码" }
                        }
                        div { class: "vv-assist-actions",
                            button {
                                r#type: "button",
                                class: "vv-btn",
                                disabled: busy || !host_ready,
                                onclick: move |_| spawn_reveal_host_password(state),
                                if revealed_password.is_empty() { "显示连接密码" } else { "重新读取" }
                            }
                            button {
                                r#type: "button",
                                class: "vv-btn",
                                disabled: revealed_password.is_empty(),
                                onclick: move |_| {
                                    let password = state.read().vv.revealed_password.clone();
                                    if super::super::actions::copy_text(&password) {
                                        state.write().vv.status = "已复制本机连接密码。".into();
                                    }
                                },
                                "复制"
                            }
                        }
                        if has_password {
                            input {
                                id: "vv-host-password-current",
                                class: "vv-field",
                                r#type: "password",
                                placeholder: "当前连接密码",
                                value: "{host_password_current}",
                                oninput: move |e| state.write().vv.host_password_current = e.value(),
                            }
                        }
                        input {
                            id: "vv-host-password-new",
                            class: "vv-field",
                            r#type: "password",
                            placeholder: "新的连接密码",
                            value: "{host_password_new}",
                            oninput: move |e| state.write().vv.host_password_new = e.value(),
                        }
                        button {
                            r#type: "button",
                            class: "vv-btn vv-btn-primary",
                            disabled: busy || !host_ready,
                            onclick: move |_| spawn_set_host_password(state),
                            "更新连接密码"
                        }
                    }
                }
                label { class: "vv-set-row",
                    Icon { kind: IconKind::Folder, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "被远程协助时允许文件互传" }
                        small { "开启后，可通过剪贴板和拖拽与主控端传输文件" }
                    }
                    span { class: "vv-set-state", if file_share { "开" } else { "关" } }
                    input {
                        class: "vv-switch",
                        r#type: "checkbox",
                        checked: file_share,
                        onchange: move |e| {
                            let enabled = e.checked();
                            if let Err(err) = persist_shared_stream_flag(state, |settings| {
                                settings.share_clipboard = enabled;
                                settings.extras.virtual_file_drag = enabled;
                            }) {
                                state.write().vv.status = err;
                            }
                        },
                    }
                }
                div { class: "vv-set-row is-stack",
                    Icon { kind: IconKind::Shield, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "客户端锁定" }
                        small { "防止客户端设置被修改" }
                        div { class: "vv-lock-head",
                            span { class: "vv-set-state", if client_lock_enabled { "开" } else { "关" } }
                            input {
                                class: "vv-switch",
                                r#type: "checkbox",
                                checked: client_lock_enabled,
                                onchange: move |e| {
                                    let mut st = state.write();
                                    st.vv.lock_expanded = true;
                                    if !e.checked() {
                                        st.vv.status = "关闭锁定前请输入当前锁定密码。".into();
                                    }
                                },
                            }
                            button {
                                r#type: "button",
                                class: "vv-icon-btn",
                                onclick: move |_| {
                                    let mut st = state.write();
                                    st.vv.lock_expanded = !st.vv.lock_expanded;
                                },
                                Icon { kind: if lock_expanded { IconKind::ChevronDown } else { IconKind::ChevronRight }, size: 16 }
                            }
                        }
                        if lock_expanded {
                            if client_lock_enabled {
                                input {
                                    id: "vv-lock-current",
                                    class: "vv-field",
                                    r#type: "password",
                                    placeholder: "当前锁定密码",
                                    value: "{lock_current}",
                                    oninput: move |e| state.write().vv.lock_current = e.value(),
                                }
                            }
                            input {
                                id: "vv-lock-password",
                                class: "vv-field",
                                r#type: "password",
                                placeholder: if client_lock_enabled { "新的锁定密码" } else { "设置锁定密码" },
                                value: "{lock_password}",
                                oninput: move |e| state.write().vv.lock_password = e.value(),
                            }
                            input {
                                id: "vv-lock-password-confirm",
                                class: "vv-field",
                                r#type: "password",
                                placeholder: "再次输入锁定密码",
                                value: "{lock_password_confirm}",
                                oninput: move |e| state.write().vv.lock_password_confirm = e.value(),
                            }
                            div { class: "vv-assist-actions",
                                button {
                                    r#type: "button",
                                    class: "vv-btn vv-btn-primary",
                                    onclick: move |_| {
                                        spawn(async move {
                                            let (enabled, current_fallback, password_fallback, confirm_fallback) = {
                                                let st = state.read();
                                                (
                                                    st.vv.client_lock_enabled,
                                                    st.vv.lock_current.clone(),
                                                    st.vv.lock_password.clone(),
                                                    st.vv.lock_password_confirm.clone(),
                                                )
                                            };
                                            let current = read_dom_field("vv-lock-current", current_fallback).await;
                                            let password = read_dom_field("vv-lock-password", password_fallback).await;
                                            let confirm = read_dom_field("vv-lock-password-confirm", confirm_fallback).await;
                                            let result = if enabled {
                                                super::state::change_client_lock(&current, &password, &confirm)
                                            } else {
                                                super::state::enable_client_lock(&password, &confirm)
                                            };
                                            let mut st = state.write();
                                            match result {
                                                Ok(()) => {
                                                    st.vv.client_lock_enabled = true;
                                                    st.vv.settings_unlocked = true;
                                                    st.vv.lock_password.clear();
                                                    st.vv.lock_password_confirm.clear();
                                                    st.vv.lock_current.clear();
                                                    st.vv.status = "已开启客户端锁定。".into();
                                                }
                                                Err(err) => st.vv.status = err,
                                            }
                                        });
                                    },
                                    if client_lock_enabled { "更新锁定密码" } else { "开启锁定" }
                                }
                                if client_lock_enabled {
                                    button {
                                        r#type: "button",
                                        class: "vv-btn",
                                        onclick: move |_| {
                                            spawn(async move {
                                                let fallback = state.read().vv.lock_current.clone();
                                                let current = read_dom_field("vv-lock-current", fallback).await;
                                                match super::state::disable_client_lock(&current) {
                                                    Ok(()) => {
                                                        let mut st = state.write();
                                                        st.vv.client_lock_enabled = false;
                                                        st.vv.settings_unlocked = true;
                                                        st.vv.lock_current.clear();
                                                        st.vv.lock_password.clear();
                                                        st.vv.lock_password_confirm.clear();
                                                        st.vv.status = "已关闭客户端锁定。".into();
                                                    }
                                                    Err(err) => state.write().vv.status = err,
                                                }
                                            });
                                        },
                                        "关闭锁定"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

struct VvKeyOption {
    label: &'static str,
    shortcuts: &'static [&'static str],
    note: &'static str,
}

const VV_LOCAL_SHORTCUTS: &[(&str, &str)] = &[
    ("Ctrl+Alt+Shift+M", "切换鼠标模式"),
    ("Ctrl+Alt+Shift+Z", "释放鼠标"),
    ("Ctrl+Alt+Shift+X", "全屏 / 窗口化"),
    ("F11", "全屏 / 窗口化"),
    ("Ctrl+Alt+Shift+P", "进入 / 退出小窗"),
    ("Ctrl+Alt+Shift+W", "切换观看 / 操控"),
    ("Ctrl+Alt+Shift+S", "切换性能浮层"),
    ("Ctrl+Alt+Shift+C", "显示 / 隐藏光标"),
    ("Ctrl+Alt+Shift+L", "切换指针锁定"),
    ("Ctrl+Alt+Shift+D", "最小化远控窗口"),
    ("Ctrl+Alt+Shift+O", "打开菜单"),
    ("Ctrl+Alt+Shift+Q", "断开远控"),
    ("Ctrl+Alt+Esc", "断开远控"),
];

const VV_FUNCTION_SHORTCUTS: &[VvKeyOption] = &[
    VvKeyOption {
        label: "使用被控端鼠标/解锁鼠标",
        shortcuts: &["Ctrl+Alt+Shift+M", "Ctrl+Alt+Shift+Z"],
        note: "当前对应切换鼠标模式和释放鼠标，暂不可改",
    },
    VvKeyOption {
        label: "被控时解除防窥模式",
        shortcuts: &[],
        note: "没有",
    },
    VvKeyOption {
        label: "切换上一个屏幕",
        shortcuts: &[],
        note: "没有。切屏目前只能从串流菜单操作",
    },
    VvKeyOption {
        label: "切换下一个屏幕",
        shortcuts: &[],
        note: "没有。切屏目前只能从串流菜单操作",
    },
    VvKeyOption {
        label: "远控窗口全屏/窗口化",
        shortcuts: &["Ctrl+Alt+Shift+X", "F11"],
        note: "暂不可改",
    },
    VvKeyOption {
        label: "显示/隐藏悬浮球",
        shortcuts: &[],
        note: "没有",
    },
    VvKeyOption {
        label: "控制端静音/取消静音",
        shortcuts: &[],
        note: "没有。静音目前只能从串流菜单操作",
    },
    VvKeyOption {
        label: "老板键（隐藏/显示所有客户端窗口）",
        shortcuts: &[],
        note: "没有",
    },
    VvKeyOption {
        label: "发送 Ctrl+Alt+Delete 组合键",
        shortcuts: &[],
        note: "没有。发送目前只能从串流菜单操作",
    },
    VvKeyOption {
        label: "打开文件传输功能",
        shortcuts: &[],
        note: "没有。文件传输目前从设备页或串流菜单打开",
    },
    VvKeyOption {
        label: "开启/关闭隐私屏保",
        shortcuts: &[],
        note: "没有。隐私屏目前只能从串流菜单操作",
    },
    VvKeyOption {
        label: "立即退出远控",
        shortcuts: &["Ctrl+Alt+Shift+Q", "Ctrl+Alt+Esc"],
        note: "暂不可改",
    },
    VvKeyOption {
        label: "切换远控窗口",
        shortcuts: &[],
        note: "没有",
    },
    VvKeyOption {
        label: "显示/隐藏网络状态",
        shortcuts: &["Ctrl+Alt+Shift+S"],
        note: "当前对应性能浮层，暂不可改",
    },
    VvKeyOption {
        label: "进入/退出小窗模式",
        shortcuts: &["Ctrl+Alt+Shift+P"],
        note: "暂不可改",
    },
    VvKeyOption {
        label: "切换观看/操控模式",
        shortcuts: &["Ctrl+Alt+Shift+W"],
        note: "暂不可改",
    },
    VvKeyOption {
        label: "显示/隐藏工具栏",
        shortcuts: &[],
        note: "没有。全屏时工具栏目前靠悬停显示",
    },
    VvKeyOption {
        label: "开关批注",
        shortcuts: &[],
        note: "没有",
    },
];

#[component]
fn VvKeyboardSettings(mut state: Signal<MatteUiState>) -> Element {
    rsx! {
        div { class: "vv-settings",
            h1 { "设置" }
            VvSettingsTabs { state, active: VvSettingsTab::Keyboard }
            div { class: "vv-key-card",
                div { class: "vv-key-head",
                    Icon { kind: IconKind::KeyRound, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "仅控制端响应的快捷键" }
                        small { "远控时按下以下快捷键，仅在控制端本地响应，不会发送到被控端。" }
                    }
                    button {
                        r#type: "button",
                        class: "vv-btn",
                        disabled: true,
                        "添加"
                    }
                }
                p { class: "vv-key-missing", "没有。还不能自行添加仅在本机响应的快捷键。" }
                p { class: "vv-key-sub", "当前内置快捷键，暂不可改" }
                for (combo, label) in VV_LOCAL_SHORTCUTS.iter().copied() {
                    div { class: "vv-key-row",
                        span { "{label}" }
                        VvKeyCaps { combo }
                    }
                }
            }
            div { class: "vv-key-card",
                div { class: "vv-key-head",
                    Icon { kind: IconKind::SlidersHorizontal, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "功能快捷键" }
                        small { "按下以下快捷键时，仅在本地触发对应功能，不会发送到被控端。" }
                    }
                    button {
                        r#type: "button",
                        class: "vv-btn",
                        disabled: true,
                        "还原默认按键"
                    }
                }
                p { class: "vv-key-missing", "没有。功能快捷键目前不能还原或改键。" }
                for item in VV_FUNCTION_SHORTCUTS.iter() {
                    div { class: "vv-key-row is-stack",
                        div { class: "vv-key-main",
                            span { "{item.label}" }
                            if item.shortcuts.is_empty() {
                                span { class: "vv-key-missing", "没有" }
                            } else {
                                div { class: "vv-key-combos",
                                    for (index, combo) in item.shortcuts.iter().copied().enumerate() {
                                        if index > 0 {
                                            span { class: "vv-key-or", "/" }
                                        }
                                        VvKeyCaps { combo }
                                    }
                                }
                            }
                        }
                        if item.note != "没有" {
                            small { class: "vv-key-note", "{item.note}" }
                        }
                    }
                }
            }
            div { class: "vv-key-card",
                div { class: "vv-key-head",
                    Icon { kind: IconKind::Monitor, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "远控 macOS 按键映射" }
                        small { "远控 macOS 时，把本机修饰键映射到 Command、Option 和 Control。" }
                    }
                    button {
                        r#type: "button",
                        class: "vv-btn",
                        disabled: true,
                        "还原默认按键"
                    }
                }
                p { class: "vv-key-missing", "没有。还没有 Win、Alt、Ctrl 到 macOS 修饰键的专用映射。" }
                div { class: "vv-key-row",
                    span { "Win 键" }
                    span { class: "vv-key-missing", "没有" }
                }
                div { class: "vv-key-row",
                    span { "Alt 键" }
                    span { class: "vv-key-missing", "没有" }
                }
                div { class: "vv-key-row",
                    span { "Ctrl 键" }
                    span { class: "vv-key-missing", "没有" }
                }
                div { class: "vv-key-row",
                    div { class: "vv-set-copy",
                        strong { "通用按键映射" }
                        small { "打开现有的本机按键映射编辑器，保存后下次串流生效。" }
                    }
                    button {
                        r#type: "button",
                        class: "vv-btn",
                        onclick: move |_| {
                            match crate::stream::edit_key_mappings() {
                                Ok(()) => state.write().vv.status = "已打开按键映射。".into(),
                                Err(err) => state.write().vv.status = err,
                            }
                        },
                        "打开"
                    }
                }
            }
        }
    }
}

#[component]
fn VvKeyCaps(combo: &'static str) -> Element {
    let parts: Vec<&str> = combo.split('+').collect();
    rsx! {
        div { class: "vv-key-combo",
            for part in parts {
                span { class: "vv-keycap", "{part}" }
            }
        }
    }
}

#[component]
fn VvNetworkSettings(
    mut state: Signal<MatteUiState>,
    busy: bool,
    local_ready: bool,
    public_enabled: bool,
    addresses: Vec<String>,
    tailscale_ready: bool,
    tailscale_ip: Option<String>,
    host_port: u16,
    host_port_custom: bool,
    host_port_input: String,
    host_port_error: String,
    custom_port_enabled: bool,
    custom_port_input: String,
    custom_port_error: String,
    rendezvous_input: String,
    rendezvous_error: String,
    rendezvous_feedback: String,
    upnp: bool,
    fec_input: String,
    ping_input: String,
    engine_error: String,
) -> Element {
    let address_text = if addresses.is_empty() {
        "还没有读到局域网地址".to_string()
    } else {
        addresses.join(" · ")
    };
    let tailscale_text = match tailscale_ip.as_deref().filter(|_| tailscale_ready) {
        Some(ip) => format!("Tailscale 已连接：{ip}"),
        None => "Tailscale 未连接或未安装".to_string(),
    };
    let shown_host_port = if host_port == 0 {
        crate::devices::DEFAULT_PORT
    } else {
        host_port
    };
    rsx! {
        div { class: "vv-settings",
            h1 { "设置" }
            VvSettingsTabs { state, active: VvSettingsTab::Network }
            div { class: "vv-set-card",
                div { class: "vv-set-row is-stack",
                    Icon { kind: IconKind::Globe, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "代理设置" }
                        small { "不使用代理、系统代理，或手动填写 HTTP / SOCKS5 代理。" }
                        p { class: "vv-key-missing", "没有。当前客户端还不能通过代理建立连接。" }
                    }
                }
            }
            div { class: "vv-set-card",
                div { class: "vv-set-row is-stack",
                    Icon { kind: IconKind::Radar, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "本机网络" }
                        small { "局域网 IP：{address_text}" }
                        small { "{tailscale_text}" }
                        if !local_ready {
                            small { "本机接收组件未就绪，部分网络项暂时不能更改" }
                        }
                    }
                    button {
                        r#type: "button",
                        class: "vv-btn",
                        disabled: busy,
                        onclick: move |_| spawn_refresh_network(state),
                        "刷新"
                    }
                }
                label { class: "vv-set-row",
                    Icon { kind: IconKind::Globe, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "允许公网直连" }
                        small { "允许从其他网络发起连接请求" }
                    }
                    span { class: "vv-set-state", if public_enabled { "开" } else { "关" } }
                    input {
                        class: "vv-switch",
                        r#type: "checkbox",
                        disabled: busy || !local_ready,
                        checked: public_enabled,
                        onchange: move |e| spawn_set_public_access(state, e.checked()),
                    }
                }
            }
            div { class: "vv-set-card",
                label { class: "vv-set-row",
                    Icon { kind: IconKind::SlidersHorizontal, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "自定义被控端口" }
                        small { "当前端口 {shown_host_port}。修改后会重启本机串流服务" }
                    }
                    input {
                        class: "vv-switch",
                        r#type: "checkbox",
                        disabled: busy || !local_ready,
                        checked: host_port_custom,
                        onchange: move |e| {
                            if e.checked() {
                                let mut st = state.write();
                                st.host_port_custom_enabled = true;
                                st.host_port_dirty = true;
                                st.host_port_error.clear();
                            } else {
                                spawn_save_host_port(state, None);
                            }
                        },
                    }
                }
                if host_port_custom {
                    div { class: "vv-set-row is-stack",
                        div { class: "vv-set-copy",
                            input {
                                id: "vv-host-port",
                                class: "vv-field",
                                placeholder: "{crate::devices::DEFAULT_PORT}",
                                value: "{host_port_input}",
                                oninput: move |e| {
                                    let mut st = state.write();
                                    st.host_port_input = e.value();
                                    st.host_port_dirty = true;
                                    st.host_port_error.clear();
                                },
                            }
                            if !host_port_error.is_empty() {
                                small { class: "vv-set-error", "{host_port_error}" }
                            }
                            button {
                                r#type: "button",
                                class: "vv-btn vv-btn-primary",
                                disabled: busy || !local_ready,
                                onclick: move |_| {
                                    spawn(async move {
                                        let fallback = state.read().host_port_input.clone();
                                        let raw = read_dom_field("vv-host-port", fallback).await;
                                        let Ok(port) = raw.trim().parse::<u16>() else {
                                            state.write().host_port_error = "请输入有效的数字端口。".into();
                                            return;
                                        };
                                        if !super::actions::valid_host_port(port) {
                                            state.write().host_port_error = format!(
                                                "被控端口须在 {} 到 {} 之间，且不能占用保留端口。",
                                                crate::devices::MIN_CUSTOM_PORT,
                                                crate::devices::MAX_CUSTOM_PORT
                                            );
                                            return;
                                        }
                                        spawn_save_host_port(state, Some(port));
                                    });
                                },
                                "应用端口"
                            }
                        }
                    }
                } else if !host_port_error.is_empty() {
                    p { class: "vv-set-error", "{host_port_error}" }
                }
                label { class: "vv-set-row",
                    Icon { kind: IconKind::Search, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "自定义连接与扫描端口" }
                        small { "未开启时，扫描和地址连接默认使用 {crate::devices::DEFAULT_PORT}" }
                    }
                    input {
                        class: "vv-switch",
                        r#type: "checkbox",
                        checked: custom_port_enabled,
                        onchange: move |e| {
                            if e.checked() {
                                let mut st = state.write();
                                st.custom_port_enabled = true;
                                st.custom_port_error.clear();
                            } else {
                                spawn_save_client_port(state, None);
                            }
                        },
                    }
                }
                if custom_port_enabled {
                    div { class: "vv-set-row is-stack",
                        div { class: "vv-set-copy",
                            input {
                                id: "vv-client-port",
                                class: "vv-field",
                                placeholder: "{crate::devices::DEFAULT_PORT}",
                                value: "{custom_port_input}",
                                oninput: move |e| {
                                    let mut st = state.write();
                                    st.custom_port_input = e.value();
                                    st.custom_port_error.clear();
                                },
                            }
                            if !custom_port_error.is_empty() {
                                small { class: "vv-set-error", "{custom_port_error}" }
                            }
                            button {
                                r#type: "button",
                                class: "vv-btn vv-btn-primary",
                                onclick: move |_| {
                                    spawn(async move {
                                        let fallback = state.read().custom_port_input.clone();
                                        let raw = read_dom_field("vv-client-port", fallback).await;
                                        match raw.trim().parse::<u16>() {
                                            Ok(port) if (crate::devices::MIN_CUSTOM_PORT..=crate::devices::MAX_CUSTOM_PORT).contains(&port) => {
                                                spawn_save_client_port(state, Some(port));
                                            }
                                            _ => {
                                                state.write().custom_port_error = format!(
                                                    "请输入 {}–{} 之间的端口。",
                                                    crate::devices::MIN_CUSTOM_PORT,
                                                    crate::devices::MAX_CUSTOM_PORT
                                                );
                                            }
                                        }
                                    });
                                },
                                "保存端口"
                            }
                        }
                    }
                }
            }
            div { class: "vv-set-card",
                div { class: "vv-set-row is-stack",
                    Icon { kind: IconKind::Link2, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "打洞服务器" }
                        small { "主控与被控端共用。每行一个 https:// 地址，连接时并发选择最快节点。" }
                        textarea {
                            id: "vv-rendezvous",
                            class: "vv-area",
                            rows: "3",
                            value: "{rendezvous_input}",
                            oninput: move |e| {
                                let mut st = state.write();
                                st.rendezvous_servers_input = e.value();
                                st.rendezvous_servers_error.clear();
                                st.rendezvous_servers_feedback.clear();
                            },
                        }
                        if !rendezvous_error.is_empty() {
                            small { class: "vv-set-error", "{rendezvous_error}" }
                        } else if !rendezvous_feedback.is_empty() {
                            small { "{rendezvous_feedback}" }
                        }
                        div { class: "vv-assist-actions",
                            button {
                                r#type: "button",
                                class: "vv-btn vv-btn-primary",
                                onclick: move |_| {
                                    spawn(async move {
                                        let fallback = state.read().rendezvous_servers_input.clone();
                                        let raw = read_dom_field("vv-rendezvous", fallback).await;
                                        spawn_save_rendezvous(state, raw, false);
                                    });
                                },
                                "保存"
                            }
                            button {
                                r#type: "button",
                                class: "vv-btn",
                                onclick: move |_| spawn_save_rendezvous(state, String::new(), true),
                                "恢复默认"
                            }
                        }
                    }
                }
            }
            div { class: "vv-set-card",
                label { class: "vv-set-row",
                    Icon { kind: IconKind::Radar, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "UPnP 自动端口映射" }
                        small { "尝试通过路由器自动开放串流端口" }
                    }
                    span { class: "vv-set-state", if upnp { "开" } else { "关" } }
                    input {
                        class: "vv-switch",
                        r#type: "checkbox",
                        checked: upnp,
                        onchange: move |e| {
                            let fec = state.read().host_engine_fec_input.clone();
                            let ping = state.read().host_engine_ping_input.clone();
                            spawn_save_engine_network(state, Some(e.checked()), fec, ping);
                        },
                    }
                }
                div { class: "vv-set-row is-stack",
                    div { class: "vv-set-copy",
                        strong { "FEC 前向纠错冗余比例" }
                        small { "1–255%，默认 20。比例越高，丢包时画面越稳" }
                        input {
                            id: "vv-fec",
                            class: "vv-field",
                            value: "{fec_input}",
                            oninput: move |e| {
                                let mut st = state.write();
                                st.host_engine_fec_input = e.value();
                                st.host_engine_error.clear();
                            },
                        }
                        strong { "心跳超时" }
                        small { "毫秒。-1 表示默认 20 秒" }
                        input {
                            id: "vv-ping",
                            class: "vv-field",
                            value: "{ping_input}",
                            oninput: move |e| {
                                let mut st = state.write();
                                st.host_engine_ping_input = e.value();
                                st.host_engine_error.clear();
                            },
                        }
                        if !engine_error.is_empty() {
                            small { class: "vv-set-error", "{engine_error}" }
                        }
                        button {
                            r#type: "button",
                            class: "vv-btn vv-btn-primary",
                            onclick: move |_| {
                                spawn(async move {
                                    let fec_fallback = state.read().host_engine_fec_input.clone();
                                    let ping_fallback = state.read().host_engine_ping_input.clone();
                                    let upnp_now = state.read().host_engine_cfg.upnp;
                                    let fec = read_dom_field("vv-fec", fec_fallback).await;
                                    let ping = read_dom_field("vv-ping", ping_fallback).await;
                                    spawn_save_engine_network(state, Some(upnp_now), fec, ping);
                                });
                            },
                            "保存传输调优"
                        }
                    }
                }
            }
        }
    }
}

fn favorite_card(
    id: &str,
    local_name: &str,
    hosts: &[crate::vvyc::CloudHost],
    piu_devices: &[crate::commands::Device],
) -> Option<(String, String, IconKind)> {
    if id == "local" {
        return Some((local_name.to_string(), "本机".into(), IconKind::Monitor));
    }
    if let Some(host) = hosts.iter().find(|host| host.id == id) {
        return Some((host.name.clone(), host_detail(host), IconKind::Monitor));
    }
    if let Some(target) = piu_target(id) {
        if let Some(device) = piu_devices
            .iter()
            .find(|device| device.target() == target || device.address == target)
        {
            return Some((
                device.name.clone(),
                format!("PiuLink · {}", device.address),
                IconKind::Link2,
            ));
        }
    }
    None
}

fn open_favorite(mut state: Signal<MatteUiState>, id: String) {
    if let Some(target) = piu_target(&id) {
        select_piu_device(state, target.to_string());
    } else {
        state.write().vv.select_device(id);
    }
}

fn host_detail(host: &crate::vvyc::CloudHost) -> String {
    if host.online {
        if host.relay_ready {
            "在线 · 可中继".into()
        } else {
            "在线".into()
        }
    } else {
        "离线".into()
    }
}

pub(crate) const VV_REMOTE_CSS: &str = r#"
#piulink-demo .v6-mode-seg {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    margin-left: 16px;
    padding: 3px;
    border-radius: 10px;
    background: var(--v6-soft);
    border: 1px solid var(--v6-line);
    flex: none;
    z-index: 2;
}
#piulink-demo .v6-mode-seg button {
    min-height: 28px;
    padding: 0 12px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: var(--v6-sub);
    font-size: 13px;
    font-weight: 650;
    cursor: pointer;
}
#piulink-demo .v6-mode-seg button.is-active {
    background: var(--v6-paper);
    color: var(--v6-text);
    box-shadow: var(--v6-shadow);
}
#piulink-demo.is-vv-mode .p-wallpaper { display: none; }
#piulink-demo.is-vv-mode #p-window,
#piulink-demo.is-vv-mode #p-home {
    background: #f4f6f8;
}
#piulink-demo.is-vv-mode #p-home {
    overflow: hidden;
}
#piulink-demo.is-vv-mode #p-titlebar.v6-top {
    height: 52px;
    min-height: 52px;
    background: #ffffff !important;
    border-bottom: 1px solid #e7edf3 !important;
}
#piulink-demo.is-vv-mode .v6-brand-btn {
    color: #1f2a37 !important;
    font-size: 16px !important;
}
#piulink-demo.is-vv-mode .v6-mode-seg {
    margin-left: 12px;
    background: #f3f6f9;
    border-color: #e3eaf1;
}
#piulink-demo.is-vv-mode .p-icon-button {
    color: #64748b;
}
#piulink-demo .vv-shell {
    min-height: 100%;
    padding: 28px 8% 40px;
    box-sizing: border-box;
}
#piulink-demo .vv-shell.is-app {
    height: 100%;
    padding: 0;
}
#piulink-demo .vv-login-card {
    width: min(420px, 100%);
    margin: 48px auto 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 28px;
    border-radius: 20px;
    background: #fff;
    border: 1px solid #e6ebf1;
    box-shadow: 0 10px 30px rgba(23, 36, 56, 0.06);
}
#piulink-demo .vv-login-brand {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
    margin-bottom: 10px;
}
#piulink-demo .vv-login-brand h1,
#piulink-demo .vv-stage-head h1,
#piulink-demo .vv-settings h1,
#piulink-demo .vv-all h1 {
    margin: 0;
    font-size: 26px;
    font-weight: 720;
    letter-spacing: -0.6px;
    color: #1f2a37;
}
#piulink-demo .vv-login-brand p,
#piulink-demo .vv-muted,
#piulink-demo .vv-status {
    margin: 0;
    color: #6b7785;
    font-size: 13px;
}
#piulink-demo .vv-login-card label {
    margin-top: 6px;
    color: #6b7785;
    font-size: 12px;
}
#piulink-demo .vv-field {
    height: 42px;
    padding: 0 12px;
    border-radius: 12px;
    border: 1px solid #d7dee7;
    background: #f7f9fb;
    color: #1f2a37;
}
#piulink-demo .vv-login-actions {
    display: flex;
    gap: 8px;
    margin-top: 8px;
}
#piulink-demo .vv-btn {
    min-height: 36px;
    padding: 0 14px;
    border-radius: 10px;
    border: 1px solid #d7dee7;
    background: #f4f7fb;
    color: #1f2a37;
    cursor: pointer;
}
#piulink-demo .vv-btn-primary {
    background: #2f6fed;
    border-color: #2f6fed;
    color: #fff;
}
#piulink-demo .vv-btn:disabled,
#piulink-demo .vv-action:disabled,
#piulink-demo .vv-quick-card:disabled {
    opacity: .55;
    cursor: default;
}
#piulink-demo .vv-app {
    display: flex;
    height: 100%;
    min-height: 0;
    background: #fff;
}
#piulink-demo .vv-side {
    width: 248px;
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 14px 10px 12px;
    background: #f5f7fa;
    border-right: 1px solid #e7edf3;
    box-sizing: border-box;
    min-height: 0;
}
#piulink-demo .vv-side-scroll {
    flex: 1;
    min-height: 0;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: 2px;
}
#piulink-demo .vv-side-empty {
    margin: 0 10px 6px 28px;
    color: #94a3b8;
    font-size: 12px;
}
#piulink-demo .vv-side-head {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 2px 4px 8px;
    color: #334155;
    font-size: 13px;
}
#piulink-demo .vv-side-group {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    padding: 0 6px;
    border: 0;
    background: transparent;
    color: #334155;
    cursor: pointer;
}
#piulink-demo .vv-side-group strong { flex: 1; text-align: left; }
#piulink-demo .vv-icon-btn {
    width: 28px;
    height: 28px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: #64748b;
    cursor: pointer;
}
#piulink-demo .vv-side-item {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    min-height: 36px;
    padding: 0 10px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: #334155;
    text-align: left;
    cursor: pointer;
}
#piulink-demo .vv-side-item span {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
}
#piulink-demo .vv-side-item.is-child {
    padding-left: 28px;
}
#piulink-demo .vv-side-item.is-active {
    background: #e8f1ff;
    box-shadow: inset 3px 0 0 #2f6fed;
    color: #1d4ed8;
}
#piulink-demo .vv-side-foot {
    margin-top: 8px;
    padding-top: 12px;
    border-top: 1px solid #e7edf3;
}
#piulink-demo .vv-icon-btn.is-fav { color: #d97706; }
#piulink-demo .vv-assist { max-width: 720px; }
#piulink-demo .vv-assist h1 { margin: 0; font-size: 26px; }
#piulink-demo .vv-assist-title {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin: 0 0 12px;
    flex-wrap: wrap;
}
#piulink-demo .vv-assist-title-actions {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 16px;
    flex-wrap: wrap;
}
#piulink-demo .vv-assist-toolbar {
    display: flex;
    align-items: center;
    justify-content: flex-start;
    gap: 16px;
    margin: 0 0 12px;
    flex-wrap: wrap;
}
#piulink-demo .vv-assist-seg {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    margin: 0;
    padding: 3px;
    border-radius: 10px;
    background: #f3f6f9;
    border: 1px solid #e3eaf1;
}
#piulink-demo .vv-assist-seg button {
    min-height: 32px;
    padding: 0 16px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: #64748b;
    font-size: 13px;
    font-weight: 650;
    cursor: pointer;
}
#piulink-demo .vv-assist-seg button.is-active {
    background: #ffffff;
    color: #1f2a37;
    box-shadow: 0 1px 3px rgba(15, 23, 42, .08);
}
#piulink-demo .vv-assist .vv-muted { margin: 0 0 12px; }
#piulink-demo .vv-assist-block {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 16px 4px;
}
#piulink-demo .vv-assist-block + .vv-assist-block {
    border-top: 1px solid #e7edf3;
}
#piulink-demo .vv-invite {
    margin: 0;
    padding: 10px 12px;
    border-radius: 10px;
    background: #f5f7fa;
    color: #334155;
    font-size: 12px;
    word-break: break-all;
}
#piulink-demo .vv-assist-input {
    min-height: 84px;
    resize: vertical;
    padding: 10px 12px;
}
#piulink-demo .vv-assist-actions {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    align-items: center;
}
#piulink-demo .vv-assist-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
}
#piulink-demo .vv-assist-toggle {
    display: flex;
    align-items: center;
    gap: 8px;
    color: #64748b;
    font-size: 13px;
}
#piulink-demo .vv-assist-kicker {
    margin: 4px 0 0;
    color: #64748b;
    font-size: 12px;
}
#piulink-demo .vv-device-code {
    margin: 0;
    font-size: 32px;
    letter-spacing: 0.08em;
    font-weight: 700;
    color: #1f2a37;
}
#piulink-demo .vv-device-code.is-pending {
    font-size: 16px;
    letter-spacing: 0;
    font-weight: 500;
    color: #64748b;
}
#piulink-demo .vv-code-row {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
}
#piulink-demo .vv-code-row small {
    display: block;
    color: #64748b;
    font-size: 12px;
    margin-bottom: 4px;
}
#piulink-demo .vv-assist-code {
    font-size: 20px;
    letter-spacing: 0.16em;
    color: #1f2a37;
}
#piulink-demo .vv-piu-share {
    display: flex;
    gap: 16px;
    align-items: flex-start;
    flex-wrap: wrap;
}
#piulink-demo .vv-qr-frame,
#piulink-demo .vv-qr-wait {
    width: 148px;
    height: 148px;
    border-radius: 16px;
    background: #fff;
    border: 1px solid #e7edf3;
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
    flex: none;
}
#piulink-demo .vv-qr-wait {
    flex-direction: column;
    gap: 8px;
    color: #64748b;
    font-size: 12px;
    text-align: center;
    padding: 12px;
    box-sizing: border-box;
}
#piulink-demo .vv-piu-share-copy {
    flex: 1;
    min-width: 220px;
    display: flex;
    flex-direction: column;
    gap: 8px;
}
#piulink-demo .vv-partner-row {
    display: grid;
    grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr) auto;
    gap: 8px;
}
#piulink-demo .vv-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #cbd5e1;
}
#piulink-demo .vv-dot.is-on { background: #22c55e; }
#piulink-demo .vv-main {
    flex: 1;
    min-width: 0;
    overflow: auto;
    padding: 20px 28px 24px;
    box-sizing: border-box;
    background: #fff;
}
#piulink-demo .vv-banner {
    margin: 0 0 12px;
    color: #64748b;
    font-size: 13px;
}
#piulink-demo .vv-banner.is-error { color: #b42318; }
#piulink-demo .vv-stage-head {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 16px;
}
#piulink-demo .vv-stage-head h1 { flex: 1; }
#piulink-demo .vv-pill {
    display: inline-flex;
    align-items: center;
    height: 22px;
    padding: 0 8px;
    border-radius: 999px;
    background: #eef2f6;
    color: #64748b;
    font-size: 12px;
}
#piulink-demo .vv-pill.is-on {
    background: #e8f8ee;
    color: #15803d;
}
#piulink-demo .vv-preview {
    width: 100%;
    min-height: 292px;
    display: flex;
    align-items: flex-end;
    justify-content: flex-start;
    padding: 0;
    border: 0;
    border-radius: 16px;
    overflow: hidden;
    background:
        linear-gradient(180deg, rgba(15, 23, 42, 0.08), rgba(15, 23, 42, 0.42)),
        linear-gradient(135deg, #6f9fbf 0%, #b7c9a4 38%, #b39a72 66%, #5f819c 100%);
    color: #fff;
    text-align: left;
    cursor: pointer;
}
#piulink-demo .vv-preview.is-offline {
    filter: saturate(0.72) brightness(0.96);
    cursor: default;
}
#piulink-demo .vv-preview.is-local {
    align-items: center;
    justify-content: center;
    background: #f4f7fb;
    color: #334155;
    cursor: default;
    filter: none;
}
#piulink-demo .vv-preview:disabled { cursor: default; }
#piulink-demo .vv-preview-copy {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    width: 100%;
    padding: 18px 20px;
    box-sizing: border-box;
    background: linear-gradient(180deg, transparent, rgba(15, 23, 42, 0.55));
}
#piulink-demo .vv-preview strong {
    color: #fff;
    font-size: 16px;
    text-shadow: 0 1px 2px rgba(15, 23, 42, 0.45);
}
#piulink-demo .vv-preview.is-local .vv-preview-copy {
    align-items: center;
    background: transparent;
    text-align: center;
}
#piulink-demo .vv-preview p {
    margin: 0;
    color: rgba(255, 255, 255, 0.88);
    font-size: 13px;
}
#piulink-demo .vv-preview.is-local p { color: #64748b; }
#piulink-demo .vv-actions {
    display: flex;
    gap: 4px;
    margin-top: 12px;
    padding: 6px;
    border-radius: 14px;
    background: #f4f6f8;
}
#piulink-demo .vv-action {
    flex: 1;
    min-height: 44px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border: 0;
    border-radius: 10px;
    background: transparent;
    color: #3f4b59;
    cursor: pointer;
}
#piulink-demo .vv-action:hover:not(:disabled) { background: #fff; color: #1f2a37; }
#piulink-demo .vv-quick { margin-top: 22px; }
#piulink-demo .vv-quick h2 {
    margin: 0 0 10px;
    font-size: 14px;
    font-weight: 650;
    color: #334155;
}
#piulink-demo .vv-quick-card {
    width: 100%;
    min-height: 148px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 16px;
    border: 1px dashed #d5dee8;
    border-radius: 16px;
    background: #fff;
    color: #64748b;
    cursor: pointer;
}
#piulink-demo .vv-all-card {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
    min-height: 108px;
    padding: 16px;
    border: 1px solid #e6edf4;
    border-radius: 14px;
    background: #fff;
    color: #334155;
    cursor: pointer;
}
#piulink-demo .vv-all-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
    gap: 12px;
    margin-top: 16px;
}
#piulink-demo .vv-all-card small,
#piulink-demo .vv-quick-card span { color: #64748b; }
#piulink-demo .vv-all { max-width: 760px; }
#piulink-demo .vv-settings { max-width: 860px; }
#piulink-demo .vv-set-tabs {
    display: flex;
    gap: 18px;
    margin: 18px 0 14px;
    border-bottom: 1px solid #e7edf3;
}
#piulink-demo .vv-set-tab {
    border: 0;
    background: transparent;
    padding: 0 0 10px;
    color: #64748b;
    font-size: 14px;
    cursor: pointer;
}
#piulink-demo .vv-set-tab.is-active {
    color: #1f2a37;
    font-weight: 700;
    box-shadow: inset 0 -2px 0 #2f6fed;
}
#piulink-demo .vv-set-card {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin-bottom: 14px;
}
#piulink-demo .vv-set-row {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 64px;
    padding: 12px 16px;
    border: 1px solid #e7edf3;
    border-radius: 14px;
    background: #fff;
    color: #334155;
}
#piulink-demo .vv-set-row.is-stack { align-items: flex-start; }
#piulink-demo .vv-lock-head {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 4px;
}
#piulink-demo .vv-set-copy .vv-assist-actions { margin-top: 4px; }
#piulink-demo .vv-set-copy {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
}
#piulink-demo .vv-set-copy strong { font-size: 14px; color: #1f2a37; }
#piulink-demo .vv-set-copy small {
    color: #64748b;
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
}
#piulink-demo .vv-settings .vv-set-copy small {
    white-space: normal;
    overflow: visible;
    text-overflow: unset;
}
#piulink-demo .vv-set-copy .vv-field { margin-top: 4px; }
#piulink-demo .vv-set-error { color: #b42318 !important; white-space: normal !important; }
#piulink-demo .vv-set-state {
    color: #64748b;
    font-size: 13px;
    min-width: 18px;
}
#piulink-demo .vv-switch {
    appearance: none;
    width: 40px;
    height: 22px;
    border-radius: 999px;
    background: #d5dde6;
    position: relative;
    cursor: pointer;
    flex: none;
}
#piulink-demo .vv-switch::after {
    content: "";
    position: absolute;
    top: 2px;
    left: 2px;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: #fff;
    transition: transform .15s ease;
}
#piulink-demo .vv-switch:checked { background: #2f6fed; }
#piulink-demo .vv-switch:checked::after { transform: translateX(18px); }
#piulink-demo .vv-switch:disabled { opacity: .55; cursor: default; }
#piulink-demo .vv-set-select {
    height: 34px;
    padding: 0 10px;
    border: 1px solid #d7dee7;
    border-radius: 10px;
    background: #f7f9fb;
    color: #1f2a37;
}
#piulink-demo .vv-key-card {
    margin-bottom: 14px;
    border: 1px solid #e7edf3;
    border-radius: 14px;
    background: #fff;
    overflow: hidden;
}
#piulink-demo .vv-key-head {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    padding: 14px 16px 10px;
}
#piulink-demo .vv-key-head .vv-btn { flex: none; }
#piulink-demo .vv-key-head .vv-set-copy small {
    white-space: normal;
    overflow: visible;
    text-overflow: unset;
}
#piulink-demo .vv-key-missing {
    margin: 0;
    padding: 0 16px 10px;
    color: #b45309;
    font-size: 13px;
    font-weight: 650;
}
#piulink-demo .vv-key-row .vv-key-missing { padding: 0; }
#piulink-demo .vv-key-sub {
    margin: 0;
    padding: 8px 16px;
    color: #64748b;
    font-size: 12px;
    background: #f8fafc;
    border-top: 1px solid #eef2f6;
}
#piulink-demo .vv-key-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 46px;
    padding: 10px 16px;
    border-top: 1px solid #eef2f6;
    color: #1f2a37;
    font-size: 14px;
}
#piulink-demo .vv-key-row.is-stack {
    flex-direction: column;
    align-items: stretch;
    gap: 4px;
}
#piulink-demo .vv-key-main {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
}
#piulink-demo .vv-key-note {
    color: #64748b;
    font-size: 12px;
}
#piulink-demo .vv-key-combos,
#piulink-demo .vv-key-combo {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 6px;
}
#piulink-demo .vv-area {
    width: 100%;
    min-height: 76px;
    margin-top: 6px;
    padding: 10px 12px;
    border-radius: 12px;
    border: 1px solid #d7dee7;
    background: #f7f9fb;
    color: #1f2a37;
    font-family: Consolas, "Cascadia Mono", monospace;
    font-size: 12.5px;
    line-height: 1.5;
    resize: vertical;
    box-sizing: border-box;
}
#piulink-demo .vv-set-row .vv-key-missing {
    padding: 4px 0 0;
}
#piulink-demo .vv-key-or {
    color: #94a3b8;
    font-size: 12px;
    align-self: center;
}
#piulink-demo .vv-keycap {
    min-width: 28px;
    padding: 3px 8px;
    border-radius: 8px;
    background: #eef4ff;
    color: #2f6fed;
    font-size: 12px;
    text-align: center;
}
#piulink-demo .vv-subpage { height: 100%; display: flex; flex-direction: column; }
#piulink-demo .vv-back {
    align-self: flex-start;
    margin: 12px 16px 0;
    border: 0;
    background: transparent;
    color: #2f6fed;
    cursor: pointer;
}
"#;
