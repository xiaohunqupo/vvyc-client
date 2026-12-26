use dioxus::prelude::*;

use crate::matte_icons::{Icon, IconKind, VvRemoteMark};

use super::actions::{
    logout, open_piu_files, open_piu_terminal, open_settings, persist_shared_stream_flag,
    read_dom_field, select_piu_device, spawn_account_auth, spawn_account_sync,
    cancel_assist_code, request_assist_code, spawn_assist_connect, spawn_enable_assist_invite, spawn_piu_discover, spawn_piu_pick_image, spawn_piu_save,
    cancel_custom_assist_code, choose_assist_verify_mode, save_custom_assist_code,
    lock_vv_client, set_assist_refresh_policy, spawn_publish_self, spawn_reveal_host_password,
    spawn_refresh_network, spawn_rotate_assist_code, spawn_vv_check_update, spawn_vv_install_update,
    submit_vv_lock_setup, unlock_vv_client, unlock_vv_with_account,
    spawn_rotate_piu_invite, spawn_add_client_port, spawn_remove_client_port, spawn_save_engine_network,
    spawn_save_host_port, spawn_save_rendezvous, spawn_set_assist_access, spawn_set_lan_stealth,
    spawn_set_host_password, spawn_set_public_access, spawn_shared_autostart,
    set_shared_theme, spawn_vv_action, switch_product_mode, device_address_matches, lan_device_online,
    disconnect_all_vv_streams, disconnect_vv_target, show_vv_remote_window, vv_id_stream_target,
};
use super::state::{
    piu_device_id, piu_target, AssistShareMode, ProductMode, VvIntent, VvMorePage, VvPane,
    VvSettingsTab, format_session_duration,
};
use super::super::state::MatteUiState;

#[component]
pub(crate) fn ModeSwitch(state: Signal<MatteUiState>) -> Element {
    let mode = state.read().vv.product_mode;
    if state.read().vv.client_locked {
        return rsx! {};
    }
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
    let login_skipped = s.vv.login_skipped;
    let login_gate = s.vv.login_gate;
    let entered = logged_in || login_skipped;
    let busy = s.vv.busy || s.busy || s.connecting;
    let searching_lan = s.vv.status.starts_with("正在搜索局域网");
    let qr_import_busy = s.qr_import_busy;
    let email = s.vv.email.clone();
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
    let assist_verify_mode = s.vv.assist_verify_mode;
    let assist_verify_open = s.vv.assist_verify_open;
    let assist_refresh_policy = s.vv.assist_refresh_policy;
    let assist_refresh_open = s.vv.assist_refresh_open;
    let assist_refresh_sub_open = s.vv.assist_refresh_sub_open;
    let custom_assist_code = s.vv.custom_assist_code.clone();
    let custom_code_editing = s.vv.custom_code_editing;
    let custom_code_draft = s.vv.custom_code_draft.clone();
    let partner_id = s.vv.partner_id.clone();
    let partner_code = s.vv.partner_code.clone();
    let partner_code_prompt = s.vv.partner_code_prompt;
    let partner_id_label = crate::vvyc::format_device_code(&partner_id);
    let assist_share = s.vv.assist_share;
    let assist_access = s.vv.assist_access;
    let lan_stealth = s.vv.lan_stealth;
    let favorites = s.vv.favorites.clone();
    let selected_favorite = s.vv.is_favorite(&selected_id);
    let selected_host = s.vv.selected_host().cloned();
    let piu_devices = s.devices.clone();
    let discovered = s.discovered.clone();
    let lan_checked = s.vv.lan_checked;
    let lan_reachable = s.vv.lan_reachable.clone();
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
    let client_lock_enabled = s.vv.client_lock_enabled;
    let client_lock_configured = s.vv.client_lock_configured;
    let lock_expanded = s.vv.lock_expanded;
    let lock_on_assist = s.vv.lock_on_assist;
    let lock_on_startup = s.vv.lock_on_startup;
    let lock_on_minimize = s.vv.lock_on_minimize;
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
    let extra_connect_ports = s.extra_connect_ports.clone();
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
    let _session_tick = s.vv.session_tick;
    let incoming_count = s.local_host.active_stream_count;
    let incoming_view_only = incoming_count > 0 && s.local_host.incoming_view_only;
    let incoming_secs = s
        .vv
        .incoming_since
        .map(|started| started.elapsed().as_secs())
        .unwrap_or(0);
    let incoming_names = incoming_controller_names(&s);
    let live_sessions = s
        .live_streams
        .iter()
        .filter(|entry| entry.running.load(std::sync::atomic::Ordering::Acquire))
        .map(|entry| LiveSessionSnap {
            target: entry.dest.target.clone(),
            ready: entry.reconfigure.is_ready(),
            elapsed_secs: entry.started_at.elapsed().as_secs(),
            view_only: entry.dest.view_only,
        })
        .collect::<Vec<_>>();
    let selected_stream_target = vv_id_stream_target(&s, &selected_id);
    let selected_live = selected_stream_target.as_ref().and_then(|target| {
        live_sessions
            .iter()
            .find(|session| session.target == *target)
            .cloned()
    });
    let controlling_ids = hosts
        .iter()
        .filter(|host| {
            vv_id_stream_target(&s, &host.id).is_some_and(|target| {
                live_sessions.iter().any(|session| session.target == target)
            })
        })
        .map(|host| host.id.clone())
        .collect::<Vec<_>>();
    let controlling_piu = piu_devices
        .iter()
        .chain(discovered.iter())
        .filter(|device| {
            live_sessions.iter().any(|session| {
                session.target == device.target() || session.target == device.address
            })
        })
        .map(|device| device.target().to_string())
        .collect::<Vec<_>>();
    drop(s);

    rsx! {
        div { class: if entered { "vv-shell is-app" } else { "vv-shell" },
            if !entered {
                VvLoginCard { state, allow_skip: true }
            } else {
                div { class: "vv-app",
                    aside { class: "vv-side",
                        div { class: "vv-side-scroll",
                            div { class: "vv-side-head",
                                button {
                                    r#type: "button",
                                    class: if pane == VvPane::VvDevices { "vv-side-group is-active" } else { "vv-side-group" },
                                    onclick: move |_| {
                                        let mut st = state.write();
                                        st.vv.devices_open = true;
                                        st.vv.pane = VvPane::VvDevices;
                                        st.vv.login_gate = !st.vv.logged_in;
                                    },
                                    Icon { kind: IconKind::Monitor, size: 16 }
                                    strong { "vv远程设备" }
                                    Icon { kind: if devices_open { IconKind::ChevronDown } else { IconKind::ChevronRight }, size: 14 }
                                }
                                button {
                                    r#type: "button",
                                    class: "vv-icon-btn",
                                    title: "刷新设备",
                                    disabled: busy || !logged_in,
                                    onclick: move |_| spawn_account_sync(state),
                                    Icon { kind: IconKind::RefreshCw, size: 14 }
                                }
                            }
                            if devices_open && entered {
                                button {
                                    r#type: "button",
                                    class: if pane == VvPane::Device && selected_id == "local" { "vv-side-item is-child is-active" } else { "vv-side-item is-child" },
                                    onclick: move |_| state.write().vv.select_device("local"),
                                    i { class: "vv-dot is-on" }
                                    Icon { kind: IconKind::Monitor, size: 16 }
                                    span { "{local_name}" }
                                    if incoming_count > 0 {
                                        span { class: "vv-ctrl-mark", title: if incoming_view_only { "正在观看" } else { "本机正在被控制" },
                                            Icon { kind: IconKind::Monitor, size: 12 }
                                        }
                                    }
                                }
                                for host in hosts.clone() {
                                    {
                                        let host_id_click = host.id.clone();
                                        let name = host.name.clone();
                                        let active = pane == VvPane::Device && selected_id == host.id;
                                        let controlling = controlling_ids.iter().any(|id| id == &host.id);
                                        let online = host.online || controlling;
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                class: if active { "vv-side-item is-child is-active" } else { "vv-side-item is-child" },
                                                onclick: move |_| state.write().vv.select_device(host_id_click.clone()),
                                                if online {
                                                    i { class: "vv-dot is-on" }
                                                } else {
                                                    i { class: "vv-dot" }
                                                }
                                                Icon { kind: IconKind::Monitor, size: 16 }
                                                span { "{name}" }
                                                if controlling {
                                                    span { class: "vv-ctrl-mark", title: "正在远控",
                                                        Icon { kind: IconKind::Monitor, size: 12 }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            div { class: "vv-side-head",
                                button {
                                    r#type: "button",
                                    class: if pane == VvPane::PiuDevices { "vv-side-group is-active" } else { "vv-side-group" },
                                    onclick: move |_| {
                                        let mut st = state.write();
                                        st.vv.piulink_open = true;
                                        st.vv.pane = VvPane::PiuDevices;
                                        st.vv.login_gate = false;
                                    },
                                    Icon { kind: IconKind::Link2, size: 16 }
                                    strong { "piulink设备" }
                                    Icon { kind: if piulink_open { IconKind::ChevronDown } else { IconKind::ChevronRight }, size: 14 }
                                }
                                button {
                                    r#type: "button",
                                    class: if searching_lan { "vv-icon-btn is-searching" } else { "vv-icon-btn" },
                                    title: if searching_lan { "正在搜索局域网" } else { "搜索局域网" },
                                    disabled: busy,
                                    onclick: move |_| spawn_piu_discover(state),
                                    Icon { kind: IconKind::RefreshCw, size: 14 }
                                }
                            }
                            if piulink_open {
                                if searching_lan {
                                    p { class: "vv-side-empty", "正在搜索局域网…" }
                                } else if piu_devices.is_empty() && discovered.is_empty() {
                                    p { class: "vv-side-empty", "还没有 PiuLink 设备" }
                                }
                                for device in piu_devices.clone() {
                                    {
                                        let target = device.target().to_string();
                                        let id = piu_device_id(&target);
                                        let name = device.name.clone();
                                        let active = pane == VvPane::Device && selected_id == id;
                                        let click_target = target.clone();
                                        let controlling = controlling_piu.iter().any(|item| item == &target);
                                        let online = controlling
                                            || lan_device_online(
                                                lan_checked,
                                                &lan_reachable,
                                                &discovered,
                                                &device.address,
                                                device.target(),
                                            );
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                class: if active { "vv-side-item is-child is-active" } else { "vv-side-item is-child" },
                                                onclick: move |_| select_piu_device(state, click_target.clone()),
                                                if online {
                                                    i { class: "vv-dot is-on" }
                                                } else {
                                                    i { class: "vv-dot" }
                                                }
                                                Icon { kind: IconKind::Link2, size: 16 }
                                                span { "{name}" }
                                                if controlling {
                                                    span { class: "vv-ctrl-mark", title: "正在远控",
                                                        Icon { kind: IconKind::Monitor, size: 12 }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                for device in discovered.clone() {
                                    {
                                        let already = piu_devices.iter().any(|saved| {
                                            saved.target() == device.target()
                                                || device_address_matches(&saved.address, &device.address)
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
                                                    i { class: "vv-dot is-on" }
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
                                onclick: move |_| {
                                    let mut st = state.write();
                                    st.vv.pane = VvPane::All;
                                    st.vv.login_gate = false;
                                },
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
                                        {
                                            let mut st = state.write();
                                            st.vv.pane = VvPane::Assist;
                                            st.vv.login_gate = false;
                                        }
                                        spawn_publish_self(state);
                                    },
                                    Icon { kind: IconKind::Link2, size: 16 }
                                    span { "开始协助" }
                                }
                                button {
                                    r#type: "button",
                                    class: if pane == VvPane::Favorites { "vv-side-item is-child is-active" } else { "vv-side-item is-child" },
                                    onclick: move |_| {
                                        let mut st = state.write();
                                        st.vv.pane = VvPane::Favorites;
                                        st.vv.login_gate = false;
                                    },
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
                        if !logged_in && login_gate {
                            VvLoginCard { state, allow_skip: false }
                        } else if pane == VvPane::Settings {
                            if settings_tab == VvSettingsTab::Keyboard {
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
                                    extra_connect_ports,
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
                                    client_lock_configured,
                                    lock_expanded,
                                    lock_on_assist,
                                    lock_on_startup,
                                    lock_on_minimize,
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
                        } else if pane == VvPane::VvDevices {
                            div { class: "vv-all",
                                h1 { "vv远程设备" }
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
                                }
                            }
                        } else if pane == VvPane::PiuDevices {
                            div { class: "vv-all",
                                h1 { "piulink设备" }
                                div { class: "vv-all-grid",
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
                                            rsx! {
                                                if !already {
                                                    button {
                                                        r#type: "button",
                                                        class: "vv-all-card",
                                                        onclick: move |_| spawn_piu_save(state, name.clone(), target.clone(), false),
                                                        Icon { kind: IconKind::Radar, size: 22 }
                                                        strong { "{name}" }
                                                        small { "附近设备" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                if piu_devices.is_empty() && discovered.is_empty() {
                                    p { class: "vv-muted", "还没有 PiuLink 设备" }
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
                                } else if assist_verify_mode == crate::vvyc::AssistVerifyMode::Custom {
                                    format!("VV远程协助\n设备ID: {local_device_code}")
                                } else if assist_verify_mode == crate::vvyc::AssistVerifyMode::Both {
                                    format!(
                                        "VV远程协助\n设备ID: {local_device_code}\n临时验证码: {local_assist_code}"
                                    )
                                } else {
                                    format!(
                                        "VV远程协助\n设备ID: {local_device_code}\n验证码: {local_assist_code}"
                                    )
                                };
                                let qr_svg = local_link
                                    .as_deref()
                                    .and_then(|link| crate::matte_ui::window::qr_svg_markup_sized(link, 148));
                                let primary_ip = addresses.first().cloned().unwrap_or_default();
                                let invite_label = if !local_installed || !local_ready {
                                    "本机接收组件未就绪"
                                } else if local_link.is_some() {
                                    "邀请已开启"
                                } else {
                                    "邀请未开启"
                                };
                                let ip_label = if primary_ip.is_empty() {
                                    "—".to_string()
                                } else {
                                    primary_ip.clone()
                                };
                                let custom_mode = assist_verify_mode == crate::vvyc::AssistVerifyMode::Custom;
                                let shown_code = if assist_code_visible {
                                    local_assist_code.clone()
                                } else {
                                    "••••••••".to_string()
                                };
                                let code_visible = assist_code_visible;
                                let custom_code_set = !custom_assist_code.is_empty();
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
                                        if assist_access {
                                            "把本机设备 ID 和临时验证码发给对方，或输入对方的设备 ID，连接时再输入临时验证码。"
                                        } else {
                                            "已关闭他人协助。同一账号下的电脑仍可通过 VV远程 连接。"
                                        }
                                    } else if assist_access {
                                        "对方可用 PiuLink 扫描二维码或打开邀请链接；也可以粘贴对方的邀请链接来连接。"
                                    } else {
                                        "粘贴对方的邀请链接来连接。"
                                    }
                                }
                                if !logged_in && assist_share == AssistShareMode::VvRemote {
                                    VvLoginCard { state, allow_skip: false }
                                } else {
                                div { class: "vv-assist-panels",
                                    if assist_share == AssistShareMode::VvRemote {
                                        if assist_access {
                                    div { class: "vv-assist-block vv-assist-panel",
                                            strong { "本设备" }
                                            div { class: "vv-device-share",
                                                div { class: "vv-device-share-col",
                                                    span { class: "vv-device-share-label", "本设备ID" }
                                                    if local_device_code.is_empty() {
                                                        p { class: "vv-device-code is-pending", "正在分配设备 ID…" }
                                                    } else {
                                                        p { class: "vv-device-code", "{local_device_code}" }
                                                    }
                                                }
                                                div { class: "vv-device-share-col is-code",
                                                    div { class: "vv-verify",
                                                        button {
                                                            r#type: "button",
                                                            class: "vv-verify-trigger",
                                                            onclick: move |_| {
                                                                let mut st = state.write();
                                                                st.vv.assist_verify_open = !st.vv.assist_verify_open;
                                                                st.vv.assist_refresh_open = false;
                                                                st.vv.assist_refresh_sub_open = false;
                                                            },
                                                            span { "验证方式：{assist_verify_mode.label()}" }
                                                            Icon { kind: IconKind::ChevronDown, size: 14 }
                                                        }
                                                        if assist_verify_open {
                                                            div {
                                                                class: "vv-verify-dismiss",
                                                                onclick: move |_| state.write().vv.assist_verify_open = false,
                                                            }
                                                            div { class: "vv-verify-pop",
                                                                for mode in [
                                                                    crate::vvyc::AssistVerifyMode::Temporary,
                                                                    crate::vvyc::AssistVerifyMode::Custom,
                                                                    crate::vvyc::AssistVerifyMode::Both,
                                                                ] {
                                                                    button {
                                                                        r#type: "button",
                                                                        class: if assist_verify_mode == mode { "is-active" } else { "" },
                                                                        onclick: move |_| choose_assist_verify_mode(state, mode),
                                                                        span {
                                                                            class: if assist_verify_mode == mode { "vv-verify-dot" } else { "vv-verify-dot is-off" },
                                                                        }
                                                                        "{mode.label()}"
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    div { class: "vv-code-line",
                                                        if custom_mode {
                                                            span { class: "vv-custom-set",
                                                                if custom_code_set { "已设置自定义验证码" } else { "未设置自定义验证码" }
                                                            }
                                                        } else {
                                                            strong {
                                                                class: if code_visible { "vv-assist-code is-visible" } else { "vv-assist-code" },
                                                                "{shown_code}"
                                                            }
                                                            button {
                                                                r#type: "button",
                                                                class: "vv-round-btn",
                                                                title: if code_visible { "隐藏验证码" } else { "显示验证码" },
                                                                onclick: move |_| {
                                                                    let mut st = state.write();
                                                                    st.vv.assist_code_visible = !st.vv.assist_code_visible;
                                                                },
                                                                Icon {
                                                                    kind: if code_visible { IconKind::EyeOff } else { IconKind::Eye },
                                                                    size: 16
                                                                }
                                                            }
                                                        }
                                                        if custom_mode {
                                                            button {
                                                                r#type: "button",
                                                                class: "vv-round-btn",
                                                                title: "设置自定义验证码",
                                                                onclick: move |_| {
                                                                    let mut st = state.write();
                                                                    st.vv.custom_code_draft.clear();
                                                                    st.vv.custom_code_editing = true;
                                                                    st.vv.status.clear();
                                                                },
                                                                Icon { kind: IconKind::Pencil, size: 16 }
                                                            }
                                                        } else {
                                                            div { class: "vv-refresh",
                                                                button {
                                                                    r#type: "button",
                                                                    class: "vv-round-btn",
                                                                    title: "验证码刷新设置",
                                                                    onclick: move |_| {
                                                                        let mut st = state.write();
                                                                        let open = !st.vv.assist_refresh_open;
                                                                        st.vv.assist_refresh_open = open;
                                                                        st.vv.assist_refresh_sub_open = open;
                                                                        st.vv.assist_verify_open = false;
                                                                    },
                                                                    Icon { kind: IconKind::Settings, size: 16 }
                                                                }
                                                                if assist_refresh_open {
                                                                    div {
                                                                        class: "vv-refresh-dismiss",
                                                                        onclick: move |_| {
                                                                            let mut st = state.write();
                                                                            st.vv.assist_refresh_open = false;
                                                                            st.vv.assist_refresh_sub_open = false;
                                                                        },
                                                                    }
                                                                    div { class: "vv-refresh-pop",
                                                                        button {
                                                                            r#type: "button",
                                                                            onclick: move |_| spawn_rotate_assist_code(state),
                                                                            Icon { kind: IconKind::RefreshCw, size: 15 }
                                                                            span { "立即刷新" }
                                                                        }
                                                                        div {
                                                                            class: "vv-refresh-parent",
                                                                            onmouseenter: move |_| state.write().vv.assist_refresh_sub_open = true,
                                                                            button {
                                                                                r#type: "button",
                                                                                class: if assist_refresh_sub_open { "is-active" } else { "" },
                                                                                onclick: move |_| {
                                                                                    let mut st = state.write();
                                                                                    st.vv.assist_refresh_sub_open = !st.vv.assist_refresh_sub_open;
                                                                                },
                                                                                Icon { kind: IconKind::RefreshCw, size: 15 }
                                                                                span { "每次远控结束" }
                                                                                Icon { kind: IconKind::ChevronRight, size: 14 }
                                                                            }
                                                                            if assist_refresh_sub_open {
                                                                                div { class: "vv-refresh-fly",
                                                                                    for policy in [
                                                                                        crate::vvyc::AssistRefreshPolicy::AfterSession,
                                                                                        crate::vvyc::AssistRefreshPolicy::Hourly,
                                                                                        crate::vvyc::AssistRefreshPolicy::Every12Hours,
                                                                                        crate::vvyc::AssistRefreshPolicy::Every24Hours,
                                                                                        crate::vvyc::AssistRefreshPolicy::Off,
                                                                                    ] {
                                                                                        button {
                                                                                            r#type: "button",
                                                                                            class: if assist_refresh_policy == policy { "is-active" } else { "" },
                                                                                            onclick: move |_| set_assist_refresh_policy(state, policy),
                                                                                            span {
                                                                                                class: if assist_refresh_policy == policy { "vv-verify-dot" } else { "vv-verify-dot is-off" },
                                                                                            }
                                                                                            "{policy.label()}"
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        button {
                                                            r#type: "button",
                                                            class: "vv-btn vv-share-copy",
                                                            disabled: share_text.is_empty(),
                                                            onclick: move |_| {
                                                                if super::super::actions::copy_text(&share_text) {
                                                                    state.write().vv.status = if custom_mode {
                                                                        "已复制本机设备 ID。".into()
                                                                    } else {
                                                                        "已复制本机设备 ID 和验证码。".into()
                                                                    };
                                                                } else {
                                                                    state.write().vv.status = "复制失败。".into();
                                                                }
                                                            },
                                                            "复制并分享"
                                                        }
                                                    }
                                                    if !custom_mode {
                                                        p { class: "vv-refresh-hint", "{assist_refresh_policy.caption()}" }
                                                    }
                                                    if assist_verify_mode == crate::vvyc::AssistVerifyMode::Both {
                                                        div { class: "vv-custom-line",
                                                            span { class: "vv-device-share-label",
                                                                if custom_code_set { "已设置自定义验证码" } else { "未设置自定义验证码" }
                                                            }
                                                            button {
                                                                r#type: "button",
                                                                class: "vv-text-btn",
                                                                onclick: move |_| {
                                                                    let mut st = state.write();
                                                                    st.vv.custom_code_draft.clear();
                                                                    st.vv.custom_code_editing = true;
                                                                    st.vv.status.clear();
                                                                },
                                                                if custom_code_set { "修改" } else { "设置" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        }
                                        div { class: "vv-assist-block vv-assist-panel",
                                            strong { "远控伙伴设备" }
                                            p { class: "vv-muted", "输入对方 VV远程 的设备 ID。连接时再输入临时验证码。" }
                                            div { class: "vv-partner-row",
                                                div { class: "vv-partner-id",
                                                    input {
                                                        class: "vv-field",
                                                        placeholder: "9 位设备 ID",
                                                        value: "{partner_id}",
                                                        disabled: busy,
                                                        maxlength: "9",
                                                        inputmode: "numeric",
                                                        oninput: move |e| {
                                                            let digits: String = e
                                                                .value()
                                                                .chars()
                                                                .filter(|ch| ch.is_ascii_digit())
                                                                .take(9)
                                                                .collect();
                                                            state.write().vv.partner_id = digits;
                                                        },
                                                        onkeydown: move |e| {
                                                            if e.key() == Key::Enter {
                                                                request_assist_code(state);
                                                            }
                                                        },
                                                    }
                                                    if !partner_id.is_empty() {
                                                        button {
                                                            r#type: "button",
                                                            class: "vv-partner-clear",
                                                            title: "清除",
                                                            disabled: busy,
                                                            onclick: move |_| state.write().vv.partner_id.clear(),
                                                            Icon { kind: IconKind::X, size: 12 }
                                                        }
                                                    }
                                                }
                                                button {
                                                    r#type: "button",
                                                    class: "vv-btn vv-btn-primary",
                                                    disabled: busy,
                                                    onclick: move |_| request_assist_code(state),
                                                    "连接"
                                                }
                                            }
                                        }
                                    } else {
                                        if assist_access {
                                        div { class: "vv-assist-block vv-assist-panel",
                                            strong { "本设备" }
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
                                                    div { class: "vv-piu-meta",
                                                        span { class: "vv-device-share-label", "设备名称" }
                                                        strong { "{local_name}" }
                                                        span { class: "vv-device-share-label", "邀请状态" }
                                                        p { "{invite_label}" }
                                                        span { class: "vv-device-share-label", "IP" }
                                                        p { "{ip_label}" }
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
                                    div { class: "vv-assist-block vv-assist-panel",
                                            strong { "远控伙伴设备" }
                                        p { class: "vv-muted", "粘贴对方的邀请链接，或选择包含邀请二维码的图片。" }
                                        textarea {
                                            class: "vv-field vv-assist-input",
                                            placeholder: "粘贴邀请链接，或输入 IP / 主机名",
                                            value: "{assist_input}",
                                            disabled: busy || qr_import_busy,
                                            oninput: move |e| state.write().vv.assist_input = e.value(),
                                        }
                                        div { class: "vv-assist-actions",
                                            button {
                                                r#type: "button",
                                                class: "vv-btn",
                                                disabled: busy || qr_import_busy,
                                                onclick: move |_| spawn_piu_pick_image(state),
                                                Icon { kind: IconKind::ImagePlus, size: 15 }
                                                if qr_import_busy { "正在识别…" } else { "选择图片" }
                                            }
                                            button {
                                                r#type: "button",
                                                class: "vv-btn",
                                                disabled: busy || qr_import_busy,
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
                                                disabled: busy || qr_import_busy,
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
                                    span { class: "vv-pill is-on",
                                        i { class: "vv-dot is-on" }
                                        "在线"
                                    }
                                    h1 { "{local_name}" }
                                }
                                if incoming_count > 0 {
                                    div { class: "vv-live-banner",
                                        div { class: "vv-live-banner-copy",
                                            strong { if incoming_view_only { "正在观看" } else { "被控中" } }
                                            span { if incoming_view_only { "其他设备正在观看本机" } else { "其他设备正在控制本机" } }
                                        }
                                        button {
                                            r#type: "button",
                                            class: "vv-live-ghost",
                                            onclick: move |_| {
                                                super::super::settings_host::spawn_host_action(
                                                    state,
                                                    "disconnectStream",
                                                    "已断开当前远端连接",
                                                );
                                            },
                                            if incoming_view_only { "断开观看" } else { "断开远控" }
                                        }
                                    }
                                    div { class: "vv-live-card",
                                        p { class: "vv-live-kicker", "正在连接的设备" }
                                        for name in incoming_names.clone() {
                                            {
                                                let duration = format_session_duration(incoming_secs);
                                                rsx! {
                                                    div { class: "vv-live-row",
                                                        div { class: "vv-live-avatar",
                                                            Icon { kind: IconKind::Monitor, size: 18 }
                                                        }
                                                        div { class: "vv-live-meta",
                                                            strong { "{name}" }
                                                            small { if incoming_view_only { "观看模式　连接时长 {duration}" } else { "远程控制　连接时长 {duration}" } }
                                                        }
                                                        button {
                                                            r#type: "button",
                                                            class: "vv-live-ghost",
                                                            onclick: move |_| {
                                                                super::super::settings_host::spawn_host_action(
                                                                    state,
                                                                    "disconnectStream",
                                                                    "已断开当前远端连接",
                                                                );
                                                            },
                                                            if incoming_view_only { "断开观看" } else { "断开远控" }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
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
                                let name = host.name.clone();
                                let detail = host_detail(&host);
                                let host_control = host.clone();
                                let host_view = host.clone();
                                let host_files = host.clone();
                                let host_term = host.clone();
                                let host_quick = host.clone();
                                let live = selected_live.clone();
                                let live_target = selected_stream_target.clone().unwrap_or_default();
                                let live_ready = live.as_ref().is_some_and(|session| session.ready);
                                let online = host.online || live.is_some();
                                let duration = live
                                    .as_ref()
                                    .map(|session| format_session_duration(session.elapsed_secs))
                                    .unwrap_or_else(|| "00:00:00".into());
                                let any_live = !live_sessions.is_empty();
                                let live_view = live.as_ref().is_some_and(|session| session.view_only);
                                rsx! {
                                    div { class: "vv-stage",
                                        div { class: "vv-stage-head",
                                            span { class: if online { "vv-pill is-on" } else { "vv-pill" },
                                                if online {
                                                    i { class: "vv-dot is-on" }
                                                }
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
                                        if live_ready {
                                            VvOutgoingLive {
                                                state,
                                                local_name: local_name.clone(),
                                                duration: duration.clone(),
                                                target: live_target.clone(),
                                                any_live,
                                                view_only: live_view,
                                            }
                                        } else {
                                            button {
                                                r#type: "button",
                                                class: if online { "vv-preview" } else { "vv-preview is-offline" },
                                                disabled: busy || !online,
                                                onclick: move |_| spawn_vv_action(state, host_control.clone(), VvIntent::Control),
                                                div { class: "vv-preview-copy",
                                                    strong { if live.is_some() { "正在建立远程连接" } else if online { "点击开始远程控制" } else { "设备当前离线" } }
                                                    p {
                                                        if live.is_some() {
                                                            "连接完成后可在此断开，或切换到远控窗口。"
                                                        } else if online {
                                                            "{detail}"
                                                        } else {
                                                            "被控端服务已停止，刷新后会显示为离线。"
                                                        }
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
                                                disabled: if live_ready { false } else { busy || !online },
                                                onclick: {
                                                    let target = live_target.clone();
                                                    move |_| {
                                                        if live_ready {
                                                            show_vv_remote_window(state, target.clone());
                                                        } else {
                                                            spawn_vv_action(state, host_quick.clone(), VvIntent::Control);
                                                        }
                                                    }
                                                },
                                                Icon { kind: IconKind::ArrowRight, size: 22 }
                                                span { if live_ready { "显示远控窗口" } else { "远程控制" } }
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
                                let live = live_sessions.iter().find(|session| {
                                    session.target == target || session.target == address
                                }).cloned();
                                let live_ready = live.as_ref().is_some_and(|session| session.ready);
                                let duration = live
                                    .as_ref()
                                    .map(|session| format_session_duration(session.elapsed_secs))
                                    .unwrap_or_else(|| "00:00:00".into());
                                let live_target = live
                                    .as_ref()
                                    .map(|session| session.target.clone())
                                    .unwrap_or_else(|| target.clone());
                                let any_live = !live_sessions.is_empty();
                                let live_view = live.as_ref().is_some_and(|session| session.view_only);
                                let online = live.is_some()
                                    || lan_device_online(
                                        lan_checked,
                                        &lan_reachable,
                                        &discovered,
                                        &address,
                                        &target,
                                    );
                                rsx! {
                                    div { class: "vv-stage",
                                        div { class: "vv-stage-head",
                                            span { class: if online { "vv-pill is-on" } else { "vv-pill" },
                                                i { class: if online { "vv-dot is-on" } else { "vv-dot" } }
                                                if online { "PiuLink" } else { "离线" }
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
                                        if live_ready {
                                            VvOutgoingLive {
                                                state,
                                                local_name: local_name.clone(),
                                                duration: duration.clone(),
                                                target: live_target.clone(),
                                                any_live,
                                                view_only: live_view,
                                            }
                                        } else {
                                            button {
                                                r#type: "button",
                                                class: if online { "vv-preview" } else { "vv-preview is-offline" },
                                                disabled: busy || !online,
                                                onclick: move |_| {
                                                    if saved {
                                                        super::super::actions::start_stream(state, control_target.clone(), "Desktop".to_string(), None, None);
                                                    } else {
                                                        spawn_piu_save(state, save_name.clone(), save_address.clone(), true);
                                                    }
                                                },
                                                div { class: "vv-preview-copy",
                                                    strong { if live.is_some() { "正在建立远程连接" } else if online { "点击开始远程控制" } else { "设备当前离线" } }
                                                    p { if online { "{address}" } else { "被控端服务已停止，刷新后会显示为离线。" } }
                                                }
                                            }
                                        }
                                        div { class: "vv-actions",
                                            button {
                                                r#type: "button",
                                                class: "vv-action",
                                                disabled: busy || !saved || !online,
                                                onclick: move |_| open_piu_files(state, files_target.clone()),
                                                Icon { kind: IconKind::Folder, size: 16 }
                                                span { "文件传输" }
                                            }
                                            button {
                                                r#type: "button",
                                                class: "vv-action",
                                                disabled: busy || !saved || !online,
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
                                                disabled: if live_ready { false } else { busy || !online },
                                                onclick: {
                                                    let target = live_target.clone();
                                                    move |_| {
                                                        if live_ready {
                                                            show_vv_remote_window(state, target.clone());
                                                        } else {
                                                            let selected = state.read().vv.selected_id.clone();
                                                            if let Some(piu) = piu_target(&selected) {
                                                                super::super::actions::start_stream(state, piu.to_string(), "Desktop".to_string(), None, None);
                                                            }
                                                        }
                                                    }
                                                },
                                                Icon { kind: IconKind::ArrowRight, size: 22 }
                                                span { if live_ready { "显示远控窗口" } else { "远程控制" } }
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
            if partner_code_prompt {
                div {
                    class: "vv-code-mask",
                    onclick: move |_| cancel_assist_code(state),
                    div {
                        class: "vv-code-dialog",
                        onclick: move |e| e.stop_propagation(),
                        strong { "输入验证码" }
                        p { class: "vv-muted", "连接到 {partner_id_label}" }
                        if !status.is_empty() {
                            p { class: if status.starts_with("正在") { "vv-muted" } else { "vv-banner is-error" }, "{status}" }
                        }
                        input {
                            class: "vv-field",
                            placeholder: "验证码",
                            value: "{partner_code}",
                            disabled: busy,
                            autofocus: true,
                            oninput: move |e| state.write().vv.partner_code = e.value(),
                            onkeydown: move |e| {
                                if e.key() == Key::Enter {
                                    spawn_assist_connect(state);
                                } else if e.key() == Key::Escape {
                                    cancel_assist_code(state);
                                }
                            },
                        }
                        div { class: "vv-code-actions",
                            button {
                                r#type: "button",
                                class: "vv-btn",
                                disabled: busy,
                                onclick: move |_| cancel_assist_code(state),
                                "取消"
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
                }
            }
            if custom_code_editing {
                div {
                    class: "vv-code-mask",
                    onclick: move |_| cancel_custom_assist_code(state),
                    div {
                        class: "vv-code-dialog",
                        onclick: move |e| e.stop_propagation(),
                        strong { "设置自定义验证码" }
                        p { class: "vv-muted", "6 到 16 位字母或数字，连接这台电脑时可以使用。" }
                        if !status.is_empty() {
                            p { class: "vv-banner is-error", "{status}" }
                        }
                        input {
                            class: "vv-field",
                            r#type: "password",
                            placeholder: "自定义验证码",
                            value: "{custom_code_draft}",
                            autofocus: true,
                            oninput: move |e| state.write().vv.custom_code_draft = e.value(),
                            onkeydown: move |e| {
                                if e.key() == Key::Enter {
                                    save_custom_assist_code(state);
                                } else if e.key() == Key::Escape {
                                    cancel_custom_assist_code(state);
                                }
                            },
                        }
                        div { class: "vv-code-actions",
                            button {
                                r#type: "button",
                                class: "vv-btn",
                                onclick: move |_| cancel_custom_assist_code(state),
                                "取消"
                            }
                            button {
                                r#type: "button",
                                class: "vv-btn vv-btn-primary",
                                onclick: move |_| save_custom_assist_code(state),
                                "保存"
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
    client_lock_configured: bool,
    lock_expanded: bool,
    lock_on_assist: bool,
    lock_on_startup: bool,
    lock_on_minimize: bool,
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
                        small { "关闭后，别人不能再用设备 ID 或邀请链接连接；同一账号仍可通过 VV远程 连接" }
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
                div { class: if lock_expanded { "vv-lock-card is-open" } else { "vv-lock-card" },
                div { class: "vv-set-row",
                    Icon { kind: IconKind::Shield, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "安全锁定" }
                        small { "防止客户端设置被修改，保障数据与使用安全" }
                    }
                    span { class: "vv-set-state", if client_lock_enabled { "开" } else { "关" } }
                    input {
                        class: "vv-switch",
                        r#type: "checkbox",
                        checked: client_lock_enabled,
                        onchange: move |e| {
                            let enabled = e.checked();
                            let mut st = state.write();
                            st.vv.lock_expanded = true;
                            if enabled {
                                if st.vv.client_lock_configured {
                                    match super::state::set_client_lock_enabled(true) {
                                        Ok(()) => {
                                            st.vv.client_lock_enabled = true;
                                            st.vv.status.clear();
                                        }
                                        Err(err) => st.vv.status = err,
                                    }
                                } else {
                                    st.vv.lock_setup_open = true;
                                    st.vv.lock_setup_then_lock = false;
                                    st.vv.lock_password.clear();
                                    st.vv.lock_password_confirm.clear();
                                    st.vv.lock_error.clear();
                                }
                            } else if st.vv.client_lock_configured {
                                st.vv.lock_disable_open = true;
                                st.vv.lock_current.clear();
                                st.vv.lock_error.clear();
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
                    div { class: "vv-lock-details",
                    div { class: "vv-set-row",
                        div { class: "vv-set-copy",
                            strong { "安全密码" }
                        }
                        if client_lock_configured {
                            span { class: "vv-lock-set", "已设置" }
                        } else {
                            span { class: "vv-set-state", "未设置" }
                        }
                        button {
                            r#type: "button",
                            class: "vv-btn",
                            onclick: move |_| {
                                let mut st = state.write();
                                st.vv.lock_error.clear();
                                st.vv.lock_password.clear();
                                st.vv.lock_password_confirm.clear();
                                st.vv.lock_current.clear();
                                if st.vv.client_lock_configured {
                                    st.vv.lock_change_open = true;
                                } else {
                                    st.vv.lock_setup_open = true;
                                    st.vv.lock_setup_then_lock = false;
                                }
                            },
                            if client_lock_configured { "修改" } else { "设置" }
                        }
                    }
                    label { class: "vv-set-row",
                        div { class: "vv-set-copy",
                            strong { "远程协助本设备期间，自动锁定客户端" }
                            small { "远程协助结束后，客户端将自动解锁" }
                        }
                        span { class: "vv-set-state", if lock_on_assist { "开" } else { "关" } }
                        input {
                            class: "vv-switch",
                            r#type: "checkbox",
                            disabled: !client_lock_enabled,
                            checked: lock_on_assist,
                            onchange: move |e| save_lock_pref(state, Some(e.checked()), None, None),
                        }
                    }
                    label { class: "vv-set-row",
                        div { class: "vv-set-copy",
                            strong { "启动时自动锁定客户端" }
                        }
                        span { class: "vv-set-state", if lock_on_startup { "开" } else { "关" } }
                        input {
                            class: "vv-switch",
                            r#type: "checkbox",
                            disabled: !client_lock_enabled,
                            checked: lock_on_startup,
                            onchange: move |e| save_lock_pref(state, None, Some(e.checked()), None),
                        }
                    }
                    label { class: "vv-set-row",
                        div { class: "vv-set-copy",
                            strong { "最小化时自动锁定客户端" }
                        }
                        span { class: "vv-set-state", if lock_on_minimize { "开" } else { "关" } }
                        input {
                            class: "vv-switch",
                            r#type: "checkbox",
                            disabled: !client_lock_enabled,
                            checked: lock_on_minimize,
                            onchange: move |e| save_lock_pref(state, None, None, Some(e.checked())),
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
    extra_connect_ports: Vec<u16>,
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
                div { class: "vv-set-row is-stack",
                    Icon { kind: IconKind::Search, size: 18 }
                    div { class: "vv-set-copy",
                        strong { "连接与扫描端口" }
                        small { "未写明端口时按列表查找。出厂包含 {crate::devices::DEFAULT_PORT} 和 {crate::devices::PIULINK_PORT}。账号登记的主机使用登记端口。" }
                        p { "出厂端口：{crate::devices::DEFAULT_PORT}、{crate::devices::PIULINK_PORT}" }
                        for port in extra_connect_ports {
                            div { class: "vv-set-row",
                                span { "{port}" }
                                button {
                                    r#type: "button",
                                    class: "vv-btn",
                                    onclick: move |_| spawn_remove_client_port(state, port),
                                    "移除"
                                }
                            }
                        }
                        input {
                            id: "vv-client-port",
                            class: "vv-field",
                            placeholder: "额外端口",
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
                                            spawn_add_client_port(state, port);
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
                            "添加端口"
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

#[component]
fn VvLoginCard(mut state: Signal<MatteUiState>, allow_skip: bool) -> Element {
    let busy = {
        let s = state.read();
        s.vv.busy || s.busy || s.connecting
    };
    let email = state.read().vv.email.clone();
    let password = state.read().vv.password.clone();
    let server = state.read().vv.server.clone();
    let status = state.read().vv.status.clone();
    rsx! {
        section { class: "vv-login-card",
            div { class: "vv-login-brand",
                VvRemoteMark { size: 42 }
                h1 { "登录 VV远程" }
                p { "登录以使用VV远程功能。您仍然可以在不登录情况下继续使用PiuLink相关功能。" }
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
                if allow_skip {
                    button {
                        r#type: "button",
                        class: "vv-btn",
                        disabled: busy,
                        onclick: move |_| {
                            let mut st = state.write();
                            st.vv.login_skipped = true;
                            st.vv.login_gate = false;
                            st.vv.pane = VvPane::Device;
                            st.vv.selected_id = "local".into();
                            st.vv.status.clear();
                            super::state::save_login_skipped(true);
                        },
                        "跳过"
                    }
                }
                div { class: "vv-login-actions-end",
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
        }
    }
}

#[component]
pub(crate) fn VvTitleActions(mut state: Signal<MatteUiState>) -> Element {
    let logged_in = state.read().vv.logged_in;
    let locked = state.read().vv.client_locked;
    let account_open = state.read().vv.account_menu_open;
    let more_open = state.read().vv.more_menu_open;
    let email = state.read().vv.email.clone();
    let update_ready = state.read().update_release.is_some();
    let update_version = state
        .read()
        .update_release
        .as_ref()
        .map(|release| release.version.clone())
        .unwrap_or_default();
    let theme_dark = match state.read().matte_theme {
        crate::settings::MatteTheme::Dark => true,
        crate::settings::MatteTheme::Light => false,
        crate::settings::MatteTheme::System => crate::settings::system_prefers_dark(),
    };
    let vdd_installed = state.read().local_host.vdd_installed;
    let vdd_warn_open = state.read().vv.vdd_warn_open;
    let host_busy = state.read().local_host_busy;
    let needs_virtual_display = !vdd_installed;
    if locked {
        return rsx! {};
    }
    rsx! {
        div {
            class: "vv-title-actions",
            onmousedown: move |e| e.stop_propagation(),
            ondoubleclick: move |e| e.stop_propagation(),
            onclick: move |e| e.stop_propagation(),
            if needs_virtual_display {
                div { class: "vv-title-slot",
                    button {
                        r#type: "button",
                        class: "vv-title-btn vv-vdd-warn-btn",
                        title: "未安装虚拟屏幕",
                        "aria-label": "未安装虚拟屏幕",
                        onclick: move |_| {
                            let mut st = state.write();
                            st.vv.vdd_warn_open = !st.vv.vdd_warn_open;
                            st.vv.account_menu_open = false;
                            st.vv.more_menu_open = false;
                        },
                        Icon { kind: IconKind::CircleAlert, size: 16 }
                    }
                    if vdd_warn_open {
                        div {
                            class: "vv-title-dismiss",
                            onclick: move |_| state.write().vv.vdd_warn_open = false,
                        }
                        div { class: "vv-vdd-pop",
                            strong { "未安装虚拟屏幕" }
                            p { "熄屏后会导致无法远程。" }
                            button {
                                r#type: "button",
                                class: "vv-vdd-install",
                                disabled: host_busy,
                                onclick: move |_| {
                                    state.write().vv.vdd_warn_open = false;
                                    super::super::settings_host::spawn_host_action(
                                        state,
                                        "wingetVdd",
                                        "虚拟显示器已安装",
                                    );
                                },
                                if host_busy { "正在安装" } else { "安装虚拟屏幕" }
                            }
                        }
                    }
                }
            }
            if logged_in {
                div { class: "vv-title-slot",
                    button {
                        r#type: "button",
                        class: "vv-title-btn",
                        title: "账户",
                        "aria-label": "账户",
                        onclick: move |_| {
                            let mut st = state.write();
                            st.vv.account_menu_open = !st.vv.account_menu_open;
                            st.vv.more_menu_open = false;
                            st.vv.vdd_warn_open = false;
                        },
                        Icon { kind: IconKind::User, size: 16 }
                    }
                    if account_open {
                        div {
                            class: "vv-title-dismiss",
                            onclick: move |_| state.write().vv.account_menu_open = false,
                        }
                        div { class: "vv-account-pop",
                            div { class: "vv-account-head",
                                span { class: "vv-account-avatar",
                                    Icon { kind: IconKind::User, size: 18 }
                                }
                                div {
                                    strong { "{email}" }
                                    small { "已登录" }
                                }
                            }
                            button {
                                r#type: "button",
                                onclick: move |_| {
                                    state.write().vv.account_menu_open = false;
                                    spawn_account_sync(state);
                                },
                                "刷新设备"
                            }
                            button {
                                r#type: "button",
                                onclick: move |_| logout(state),
                                "退出登录"
                            }
                        }
                    }
                }
            }
            div { class: "vv-title-slot",
                button {
                    r#type: "button",
                    class: "vv-title-btn",
                    title: "更多",
                    "aria-label": "更多",
                    onclick: move |_| {
                        let mut st = state.write();
                        st.vv.more_menu_open = !st.vv.more_menu_open;
                        st.vv.account_menu_open = false;
                        st.vv.vdd_warn_open = false;
                    },
                    Icon { kind: IconKind::Menu, size: 16 }
                    if update_ready {
                        span { class: "vv-title-dot" }
                    }
                }
                if more_open {
                    div {
                        class: "vv-title-dismiss",
                        onclick: move |_| state.write().vv.more_menu_open = false,
                    }
                    div { class: "vv-more-pop",
                        button {
                            r#type: "button",
                            onclick: move |_| lock_vv_client(state),
                            Icon { kind: IconKind::Lock, size: 15 }
                            span { "安全锁定" }
                        }
                        button {
                            r#type: "button",
                            onclick: move |_| open_more_page(state, VvMorePage::Help),
                            Icon { kind: IconKind::MessageCircle, size: 15 }
                            span { "帮助与反馈" }
                        }
                        button {
                            r#type: "button",
                            onclick: move |_| open_more_page(state, VvMorePage::Support),
                            Icon { kind: IconKind::MessageCircle, size: 15 }
                            span { "在线客服" }
                        }
                        button {
                            r#type: "button",
                            onclick: move |_| open_more_page(state, VvMorePage::AddDevice),
                            Icon { kind: IconKind::Plus, size: 15 }
                            span { "如何添加设备" }
                        }
                        button {
                            r#type: "button",
                            onclick: move |_| open_more_page(state, VvMorePage::About),
                            Icon { kind: IconKind::CircleAlert, size: 15 }
                            span { "关于" }
                        }
                        button {
                            r#type: "button",
                            class: "vv-more-update",
                            onclick: move |_| spawn_vv_check_update(state),
                            Icon { kind: IconKind::ArrowUpRight, size: 15 }
                            span { "检查更新" }
                            if update_ready {
                                em { "可更新" }
                            }
                        }
                        if update_ready {
                            p { class: "vv-more-note", "发现新版本 {update_version}" }
                        }
                        div { class: "vv-more-theme",
                            span { "配色" }
                            div { class: "vv-theme-seg", role: "tablist", "aria-label": "配色",
                                button {
                                    r#type: "button",
                                    class: if theme_dark { "" } else { "is-active" },
                                    role: "tab",
                                    "aria-selected": !theme_dark,
                                    onclick: move |_| set_shared_theme(state, false),
                                    "浅色"
                                }
                                button {
                                    r#type: "button",
                                    class: if theme_dark { "is-active" } else { "" },
                                    role: "tab",
                                    "aria-selected": theme_dark,
                                    onclick: move |_| set_shared_theme(state, true),
                                    "深色"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub(crate) fn VvOverlay(mut state: Signal<MatteUiState>) -> Element {
    let locked = state.read().vv.client_locked;
    let unlocking = state.read().vv.lock_unlocking;
    let visible = state.read().vv.lock_password_visible;
    let draft = state.read().vv.client_lock_draft.clone();
    let setup_open = state.read().vv.lock_setup_open;
    let setup_then_lock = state.read().vv.lock_setup_then_lock;
    let change_open = state.read().vv.lock_change_open;
    let disable_open = state.read().vv.lock_disable_open;
    let lock_password = state.read().vv.lock_password.clone();
    let lock_confirm = state.read().vv.lock_password_confirm.clone();
    let lock_current = state.read().vv.lock_current.clone();
    let email = mask_account(&state.read().vv.email);
    let status = state.read().vv.lock_error.clone();
    let account_offer = state.read().vv.lock_account_offer;
    let account_mode = state.read().vv.lock_account_mode;
    let account_visible = state.read().vv.lock_account_visible;
    let account_draft = state.read().vv.lock_account_draft.clone();
    let account_busy = state.read().vv.lock_account_busy;
    let page = state.read().vv.more_page;
    let update_busy = state.read().update_busy;
    let update_status = state.read().update_status.clone();
    let update_version = state
        .read()
        .update_release
        .as_ref()
        .map(|release| release.version.clone());
    let prepared = state.read().prepared_update.is_some();
    let version = crate::settings::installed_version_label(&state.read().exe_path);
    let vv_version = super::VV_REMOTE_VERSION.trim();
    let piulink_version = env!("CARGO_PKG_VERSION");
    rsx! {
        if locked {
            div { class: "vv-lock-screen",
                div { class: "vv-lock-brand",
                    VvRemoteMark { size: 28 }
                    span { "VV远程" }
                }
                div { class: "vv-lock-hero",
                    span { class: "vv-lock-shield",
                        Icon { kind: IconKind::Lock, size: 42 }
                    }
                    if !unlocking {
                        h1 { "客户端已锁定" }
                        p { "防止客户端设置被修改，保障数据与使用安全" }
                    }
                }
                if !email.is_empty() {
                    p { class: "vv-lock-account", "{email}" }
                }
                if unlocking {
                    div { class: "vv-lock-form",
                        div { class: "vv-lock-field",
                            input {
                                id: "vv-client-unlock",
                                r#type: if visible { "text" } else { "password" },
                                placeholder: "锁定密码",
                                value: "{draft}",
                                autofocus: true,
                                oninput: move |e| state.write().vv.client_lock_draft = e.value(),
                                onkeydown: move |e| {
                                    if e.key() == Key::Enter {
                                        unlock_vv_client(state);
                                    }
                                },
                            }
                            button {
                                r#type: "button",
                                class: "vv-lock-eye",
                                title: if visible { "隐藏密码" } else { "显示密码" },
                                onclick: move |_| {
                                    let mut st = state.write();
                                    st.vv.lock_password_visible = !st.vv.lock_password_visible;
                                },
                                Icon { kind: if visible { IconKind::EyeOff } else { IconKind::Eye }, size: 16 }
                            }
                        }
                        if !status.is_empty() {
                            p { class: "vv-lock-error", "{status}" }
                        }
                        button {
                            r#type: "button",
                            class: "vv-lock-primary",
                            onclick: move |_| unlock_vv_client(state),
                            "确定解锁"
                        }
                        if account_offer {
                            if !account_mode {
                                button {
                                    r#type: "button",
                                    class: "vv-lock-alt",
                                    onclick: move |_| {
                                        let mut st = state.write();
                                        st.vv.lock_account_mode = true;
                                        st.vv.lock_account_draft.clear();
                                        st.vv.lock_account_visible = false;
                                        if st.vv.lock_error.starts_with("锁定密码不正确") {
                                            st.vv.lock_error.clear();
                                        }
                                    },
                                    "使用账号密码解锁"
                                }
                            } else {
                                div { class: "vv-lock-field is-account",
                                    input {
                                        id: "vv-account-unlock",
                                        r#type: if account_visible { "text" } else { "password" },
                                        placeholder: "账号密码",
                                        value: "{account_draft}",
                                        autofocus: true,
                                        oninput: move |e| state.write().vv.lock_account_draft = e.value(),
                                        onkeydown: move |e| {
                                            if e.key() == Key::Enter {
                                                unlock_vv_with_account(state);
                                            }
                                        },
                                    }
                                    button {
                                        r#type: "button",
                                        class: "vv-lock-eye",
                                        title: if account_visible { "隐藏密码" } else { "显示密码" },
                                        onclick: move |_| {
                                            let mut st = state.write();
                                            st.vv.lock_account_visible = !st.vv.lock_account_visible;
                                        },
                                        Icon { kind: if account_visible { IconKind::EyeOff } else { IconKind::Eye }, size: 16 }
                                    }
                                }
                                button {
                                    r#type: "button",
                                    class: "vv-lock-primary",
                                    disabled: account_busy,
                                    onclick: move |_| unlock_vv_with_account(state),
                                    if account_busy { "正在验证…" } else { "账号密码解锁" }
                                }
                            }
                        }
                    }
                } else {
                    button {
                        r#type: "button",
                        class: "vv-lock-primary",
                        onclick: move |_| {
                            let mut st = state.write();
                            st.vv.lock_unlocking = true;
                            st.vv.client_lock_draft.clear();
                            st.vv.lock_fail_count = super::state::unlock_fail_count();
                            st.vv.lock_account_offer = st.vv.lock_fail_count >= 3;
                            st.vv.lock_account_mode = false;
                            st.vv.lock_account_draft.clear();
                            st.vv.lock_error.clear();
                        },
                        "立即解锁"
                    }
                }
            }
        } else if setup_open {
            div {
                class: "vv-more-mask",
                onclick: move |_| {
                    let mut st = state.write();
                    st.vv.lock_setup_open = false;
                    st.vv.lock_setup_then_lock = false;
                    st.vv.lock_error.clear();
                    st.vv.lock_password.clear();
                    st.vv.lock_password_confirm.clear();
                },
                div {
                    class: "vv-more-dialog",
                    onclick: move |e| e.stop_propagation(),
                    strong { "安全锁定" }
                    p {
                        if setup_then_lock {
                            "这是第一次设置安全密码。设置后，客户端会立即锁定，之后需要这组密码才能继续使用。"
                        } else {
                            "安全密码只需设置一次。之后可在更多菜单里使用安全锁定。"
                        }
                    }
                    input {
                        id: "vv-lock-setup-password",
                        class: "vv-field",
                        r#type: "password",
                        placeholder: "锁定密码",
                        value: "{lock_password}",
                        oninput: move |e| state.write().vv.lock_password = e.value(),
                    }
                    input {
                        id: "vv-lock-setup-confirm",
                        class: "vv-field",
                        r#type: "password",
                        placeholder: "再次输入锁定密码",
                        value: "{lock_confirm}",
                        oninput: move |e| state.write().vv.lock_password_confirm = e.value(),
                        onkeydown: move |e| {
                            if e.key() == Key::Enter {
                                submit_vv_lock_setup(state);
                            }
                        },
                    }
                    if !status.is_empty() {
                        p { class: "vv-lock-error", "{status}" }
                    }
                    div { class: "vv-code-actions",
                        button {
                            r#type: "button",
                            class: "vv-btn vv-btn-primary",
                            onclick: move |_| submit_vv_lock_setup(state),
                            if setup_then_lock { "开启并锁定" } else { "保存" }
                        }
                        button {
                            r#type: "button",
                            class: "vv-btn",
                            onclick: move |_| {
                                let mut st = state.write();
                                st.vv.lock_setup_open = false;
                                st.vv.lock_setup_then_lock = false;
                                st.vv.lock_error.clear();
                                st.vv.lock_password.clear();
                                st.vv.lock_password_confirm.clear();
                            },
                            "取消"
                        }
                    }
                }
            }
        } else if change_open {
            div {
                class: "vv-more-mask",
                onclick: move |_| close_lock_change(state),
                div {
                    class: "vv-more-dialog",
                    onclick: move |e| e.stop_propagation(),
                    strong { "修改安全密码" }
                    p { "输入当前安全密码后，设置新的安全密码。" }
                    input {
                        id: "vv-lock-change-current",
                        class: "vv-field",
                        r#type: "password",
                        placeholder: "当前安全密码",
                        value: "{lock_current}",
                        oninput: move |e| state.write().vv.lock_current = e.value(),
                    }
                    input {
                        id: "vv-lock-change-password",
                        class: "vv-field",
                        r#type: "password",
                        placeholder: "新的安全密码",
                        value: "{lock_password}",
                        oninput: move |e| state.write().vv.lock_password = e.value(),
                    }
                    input {
                        id: "vv-lock-change-confirm",
                        class: "vv-field",
                        r#type: "password",
                        placeholder: "再次输入新的安全密码",
                        value: "{lock_confirm}",
                        oninput: move |e| state.write().vv.lock_password_confirm = e.value(),
                    }
                    if !status.is_empty() {
                        p { class: "vv-lock-error", "{status}" }
                    }
                    div { class: "vv-code-actions",
                        button {
                            r#type: "button",
                            class: "vv-btn vv-btn-primary",
                            onclick: move |_| submit_lock_change(state),
                            "保存"
                        }
                        button {
                            r#type: "button",
                            class: "vv-btn",
                            onclick: move |_| close_lock_change(state),
                            "取消"
                        }
                    }
                }
            }
        } else if disable_open {
            div {
                class: "vv-more-mask",
                onclick: move |_| close_lock_disable(state),
                div {
                    class: "vv-more-dialog",
                    onclick: move |e| e.stop_propagation(),
                    strong { "关闭安全锁定" }
                    p { "关闭前请输入当前安全密码。密码会保留，下次开启时不用重新设置。" }
                    input {
                        id: "vv-lock-disable-current",
                        class: "vv-field",
                        r#type: "password",
                        placeholder: "当前安全密码",
                        value: "{lock_current}",
                        oninput: move |e| state.write().vv.lock_current = e.value(),
                    }
                    if !status.is_empty() {
                        p { class: "vv-lock-error", "{status}" }
                    }
                    div { class: "vv-code-actions",
                        button {
                            r#type: "button",
                            class: "vv-btn vv-btn-primary",
                            onclick: move |_| submit_lock_disable(state),
                            "关闭"
                        }
                        button {
                            r#type: "button",
                            class: "vv-btn",
                            onclick: move |_| close_lock_disable(state),
                            "取消"
                        }
                    }
                }
            }
        } else if let Some(page) = page {
            div {
                class: "vv-more-mask",
                onclick: move |_| state.write().vv.more_page = None,
                div {
                    class: "vv-more-dialog",
                    onclick: move |e| e.stop_propagation(),
                    strong {
                        match page {
                            VvMorePage::About => "关于 VV远程",
                            VvMorePage::Help => "帮助与反馈",
                            VvMorePage::Support => "在线客服",
                            VvMorePage::AddDevice => "如何添加设备",
                            VvMorePage::Update => "检查更新",
                        }
                    }
                    match page {
                        VvMorePage::About => rsx! {
                            p { "VV远程用于通过账号连接自己的电脑，也可以在开始协助页用设备 ID 接受远程协助。" }
                            p { "VV远程基于 PiuLink 开发，感谢社区贡献。" }
                            div { class: "vv-about-versions",
                                p { "VV远程版本 {vv_version}" }
                                p { "基于 PiuLink {piulink_version}" }
                            }
                        },
                        VvMorePage::Help => rsx! {
                            p { "连接失败时，先确认对方已开启允许他人远程协助，并核对设备 ID 和验证码。" }
                            p { "验证码不区分大小写。临时验证码可以在开始协助页刷新。" }
                            p { "本机问题可以到设置里查看网络、端口和串流服务状态。" }
                        },
                        VvMorePage::Support => rsx! {
                            p { "在线客服暂未开通。" }
                            p { "可以先查看帮助与反馈，或到设置中检查本机网络和串流服务。" }
                        },
                        VvMorePage::AddDevice => rsx! {
                            p { "登录同一个账号后，账号下的电脑会出现在左侧设备列表中。" }
                            p { "协助别人时，打开开始协助，输入对方的 9 位设备 ID，连接时再输入验证码。" }
                            p { "让别人协助这台电脑时，打开允许他人远程协助，把本机设备 ID 和验证码发给对方。" }
                        },
                        VvMorePage::Update => rsx! {
                            p { class: "vv-muted", "当前版本 {version}" }
                            if !update_status.is_empty() {
                                p { "{update_status}" }
                            }
                            if let Some(found) = update_version.clone() {
                                p { "可更新到 {found}" }
                            }
                        },
                    }
                    div { class: "vv-code-actions",
                        if page == VvMorePage::Update {
                            button {
                                r#type: "button",
                                class: "vv-btn",
                                disabled: update_busy,
                                onclick: move |_| spawn_vv_check_update(state),
                                if update_busy { "检查中…" } else { "重新检查" }
                            }
                            if update_version.is_some() || prepared {
                                button {
                                    r#type: "button",
                                    class: "vv-btn vv-btn-primary",
                                    disabled: update_busy,
                                    onclick: move |_| spawn_vv_install_update(state),
                                    if prepared { "立即安装" } else { "下载更新" }
                                }
                            }
                        }
                        button {
                            r#type: "button",
                            class: "vv-btn",
                            onclick: move |_| state.write().vv.more_page = None,
                            "关闭"
                        }
                    }
                }
            }
        }
    }
}

fn save_lock_pref(
    mut state: Signal<MatteUiState>,
    assist: Option<bool>,
    startup: Option<bool>,
    minimize: Option<bool>,
) {
    let prefs = {
        let st = state.read();
        super::state::ClientLockPrefs {
            lock_on_assist: assist.unwrap_or(st.vv.lock_on_assist),
            lock_on_startup: startup.unwrap_or(st.vv.lock_on_startup),
            lock_on_minimize: minimize.unwrap_or(st.vv.lock_on_minimize),
        }
    };
    match super::state::save_client_lock_prefs(prefs) {
        Ok(()) => {
            let mut st = state.write();
            st.vv.lock_on_assist = prefs.lock_on_assist;
            st.vv.lock_on_startup = prefs.lock_on_startup;
            st.vv.lock_on_minimize = prefs.lock_on_minimize;
            st.vv.status.clear();
        }
        Err(err) => state.write().vv.status = err,
    }
}

fn close_lock_change(mut state: Signal<MatteUiState>) {
    let mut st = state.write();
    st.vv.lock_change_open = false;
    st.vv.lock_error.clear();
    st.vv.lock_current.clear();
    st.vv.lock_password.clear();
    st.vv.lock_password_confirm.clear();
}

fn close_lock_disable(mut state: Signal<MatteUiState>) {
    let mut st = state.write();
    st.vv.lock_disable_open = false;
    st.vv.lock_error.clear();
    st.vv.lock_current.clear();
}

fn submit_lock_change(mut state: Signal<MatteUiState>) {
    spawn(async move {
        let (current_fallback, password_fallback, confirm_fallback) = {
            let st = state.read();
            (
                st.vv.lock_current.clone(),
                st.vv.lock_password.clone(),
                st.vv.lock_password_confirm.clone(),
            )
        };
        let current = read_dom_field("vv-lock-change-current", current_fallback).await;
        let password = read_dom_field("vv-lock-change-password", password_fallback).await;
        let confirm = read_dom_field("vv-lock-change-confirm", confirm_fallback).await;
        match super::state::change_client_lock(&current, &password, &confirm) {
            Ok(()) => close_lock_change(state),
            Err(err) => state.write().vv.lock_error = err,
        }
    });
}

fn submit_lock_disable(mut state: Signal<MatteUiState>) {
    spawn(async move {
        let fallback = state.read().vv.lock_current.clone();
        let current = read_dom_field("vv-lock-disable-current", fallback).await;
        match super::state::disable_client_lock(&current) {
            Ok(()) => {
                let mut st = state.write();
                st.vv.client_lock_enabled = false;
                st.vv.lock_disable_open = false;
                st.vv.lock_error.clear();
                st.vv.lock_current.clear();
                st.vv.status.clear();
            }
            Err(err) => state.write().vv.lock_error = err,
        }
    });
}

fn open_more_page(mut state: Signal<MatteUiState>, page: VvMorePage) {
    let mut st = state.write();
    st.vv.account_menu_open = false;
    st.vv.more_menu_open = false;
    st.vv.more_page = Some(page);
    st.vv.vdd_warn_open = false;
}

fn mask_account(account: &str) -> String {
    let account = account.trim();
    if account.is_empty() {
        return String::new();
    }
    if let Some((name, domain)) = account.split_once('@') {
        let first = name.chars().next().unwrap_or('*');
        return format!("{first}***@{domain}");
    }
    let chars: Vec<char> = account.chars().collect();
    if chars.len() <= 4 {
        return "****".into();
    }
    let head: String = chars.iter().take(2).collect();
    let tail: String = chars[chars.len() - 2..].iter().collect();
    format!("{head}****{tail}")
}

fn open_favorite(mut state: Signal<MatteUiState>, id: String) {
    if let Some(target) = piu_target(&id) {
        select_piu_device(state, target.to_string());
    } else {
        state.write().vv.select_device(id);
    }
}

#[derive(Clone)]
struct LiveSessionSnap {
    target: String,
    ready: bool,
    elapsed_secs: u64,
    view_only: bool,
}

#[component]
fn VvOutgoingLive(
    state: Signal<MatteUiState>,
    local_name: String,
    duration: String,
    target: String,
    any_live: bool,
    view_only: bool,
) -> Element {
    rsx! {
        div { class: "vv-live-banner",
            div { class: "vv-live-banner-copy",
                strong { if view_only { "正在观看" } else { "被控中" } }
                span { if view_only { "本机正在观看此电脑" } else { "本机正在控制此电脑" } }
            }
            button {
                r#type: "button",
                class: "vv-live-ghost",
                onclick: move |_| {
                    if any_live {
                        disconnect_all_vv_streams(state);
                    }
                },
                if view_only { "断开观看" } else { "断开所有远控" }
            }
        }
        div { class: "vv-live-card",
            p { class: "vv-live-kicker", "本账号设备" }
            div { class: "vv-live-row",
                div { class: "vv-live-avatar",
                    Icon { kind: IconKind::Monitor, size: 18 }
                }
                div { class: "vv-live-meta",
                    strong {
                        "{local_name}"
                        em { "本机" }
                    }
                    small { if view_only { "观看模式　连接时长 {duration}" } else { "远程控制　连接时长 {duration}" } }
                }
                button {
                    r#type: "button",
                    class: "vv-live-ghost",
                    onclick: {
                        let target = target.clone();
                        move |_| disconnect_vv_target(state, target.clone())
                    },
                    if view_only { "断开观看" } else { "断开远控" }
                }
            }
        }
        div { class: "vv-preview is-live",
            div { class: "vv-live-preview",
                Icon { kind: IconKind::Monitor, size: 42 }
                p { if view_only { "已建立观看连接" } else { "已建立远程连接" } }
                button {
                    r#type: "button",
                    class: "vv-live-show",
                    onclick: move |_| show_vv_remote_window(state, target.clone()),
                    if view_only { "显示观看窗口" } else { "显示远控窗口" }
                }
            }
        }
    }
}

fn incoming_controller_names(state: &MatteUiState) -> Vec<String> {
    let fingerprints = &state.local_host.active_stream_fingerprints;
    if fingerprints.is_empty() {
        if state.local_host.active_stream_count == 0 {
            return Vec::new();
        }
        return (0..state.local_host.active_stream_count)
            .map(|index| format!("远端设备 {}", index + 1))
            .collect();
    }
    fingerprints
        .iter()
        .map(|fingerprint| {
            state
                .auth_devices
                .iter()
                .find(|device| device.fingerprint == *fingerprint)
                .map(|device| device.name.clone())
                .filter(|name| !name.trim().is_empty())
                .unwrap_or_else(|| "远端设备".into())
        })
        .collect()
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
    z-index: 30;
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
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin-top: 8px;
}
#piulink-demo .vv-login-actions-end {
    display: flex;
    gap: 8px;
    margin-left: auto;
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
#piulink-demo .vv-side-group.is-active {
    background: #e8f1ff;
    color: #1d4ed8;
}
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
#piulink-demo .vv-icon-btn.is-searching svg {
    animation: vv-search-spin .8s linear infinite;
}
@keyframes vv-search-spin {
    to { transform: rotate(360deg); }
}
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
#piulink-demo .vv-assist-panels {
    display: flex;
    flex-direction: column;
    gap: 14px;
}
#piulink-demo .vv-assist-block {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 16px 4px;
}
#piulink-demo .vv-assist-panel {
    padding: 18px 20px;
    border: 1px solid #e7edf3;
    border-radius: 16px;
    background: #ffffff;
    box-shadow: 0 8px 22px rgba(23, 36, 56, 0.04);
}
#piulink-demo .vv-assist-panel > strong {
    font-size: 15px;
    color: #1f2a37;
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
#piulink-demo .vv-device-share {
    display: flex;
    align-items: flex-start;
    gap: 56px;
    flex-wrap: wrap;
}
#piulink-demo .vv-device-share-col {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
}
#piulink-demo .vv-device-share-col.is-code {
    flex: 1;
}
#piulink-demo .vv-device-share-label {
    color: #8b95a1;
    font-size: 13px;
    line-height: 1.2;
}
#piulink-demo .vv-device-code {
    margin: 0;
    font-size: 28px;
    letter-spacing: 0.06em;
    font-weight: 700;
    line-height: 1.15;
    color: #1f2a37;
}
#piulink-demo .vv-device-code.is-pending {
    font-size: 16px;
    letter-spacing: 0;
    font-weight: 500;
    color: #64748b;
}
#piulink-demo .vv-code-line {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 34px;
    flex-wrap: wrap;
}
#piulink-demo .vv-assist-code {
    min-width: 7.2em;
    font-size: 22px;
    letter-spacing: 0.22em;
    line-height: 1;
    color: #1f2a37;
}
#piulink-demo .vv-assist-code.is-visible {
    letter-spacing: 0.12em;
}
#piulink-demo .vv-round-btn {
    box-sizing: border-box;
    width: 32px;
    height: 32px;
    min-width: 32px;
    min-height: 32px;
    padding: 0;
    border: 1px solid #e5e7eb;
    border-radius: 50%;
    background: #fff;
    color: #64748b;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    cursor: pointer;
}
#piulink-demo .vv-round-btn:hover {
    background: #f8fafc;
    color: #334155;
}
#piulink-demo .vv-share-copy {
    min-height: 32px;
    padding: 0 14px;
    border-radius: 8px;
    border: 1px solid #d7dee7;
    background: #fff;
    color: #1f2a37;
}
#piulink-demo .vv-refresh-hint {
    margin: 0;
    color: #8b95a1;
    font-size: 12px;
    line-height: 1.3;
}
#piulink-demo .vv-refresh {
    position: relative;
    display: inline-flex;
}
#piulink-demo .vv-refresh-dismiss {
    position: fixed;
    inset: 0;
    z-index: 8;
}
#piulink-demo .vv-refresh-pop,
#piulink-demo .vv-refresh-fly {
    position: absolute;
    z-index: 9;
    min-width: 168px;
    padding: 6px;
    border: 1px solid #e7edf3;
    border-radius: 12px;
    background: #fff;
    box-shadow: 0 10px 28px rgba(15, 23, 42, 0.14);
    display: flex;
    flex-direction: column;
}
#piulink-demo .vv-refresh-pop {
    top: calc(100% + 6px);
    right: 0;
}
#piulink-demo .vv-refresh-parent {
    position: relative;
}
#piulink-demo .vv-refresh-fly {
    left: calc(100% + 4px);
    top: 0;
    min-width: 148px;
}
#piulink-demo .vv-refresh-pop button,
#piulink-demo .vv-refresh-fly button {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    min-height: 36px;
    padding: 0 10px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: #1f2a37;
    text-align: left;
    cursor: pointer;
}
#piulink-demo .vv-refresh-pop button span {
    flex: 1;
}
#piulink-demo .vv-refresh-pop button:hover,
#piulink-demo .vv-refresh-pop button.is-active,
#piulink-demo .vv-refresh-fly button:hover,
#piulink-demo .vv-refresh-fly button.is-active {
    background: #f4f7fb;
}
#piulink-demo .vv-verify {
    position: relative;
    display: inline-flex;
    align-items: center;
    width: fit-content;
}
#piulink-demo .vv-verify-trigger {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    min-height: 0;
    padding: 0;
    border: 0;
    background: transparent;
    color: #8b95a1;
    font-size: 13px;
    line-height: 1.2;
    cursor: pointer;
}
#piulink-demo .vv-verify-dismiss {
    position: fixed;
    inset: 0;
    z-index: 6;
}
#piulink-demo .vv-verify-pop {
    position: absolute;
    top: calc(100% + 6px);
    left: 0;
    z-index: 7;
    min-width: 188px;
    padding: 6px;
    border: 1px solid #e7edf3;
    border-radius: 12px;
    background: #fff;
    box-shadow: 0 10px 28px rgba(15, 23, 42, 0.14);
    display: flex;
    flex-direction: column;
}
#piulink-demo .vv-verify-pop button {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    min-height: 36px;
    padding: 0 10px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: #1f2a37;
    text-align: left;
    cursor: pointer;
}
#piulink-demo .vv-verify-pop button:hover,
#piulink-demo .vv-verify-pop button.is-active {
    background: #f4f7fb;
}
#piulink-demo .vv-verify-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #1f2a37;
    flex: none;
}
#piulink-demo .vv-verify-dot.is-off {
    background: transparent;
}
#piulink-demo .vv-custom-line {
    display: flex;
    align-items: center;
    gap: 8px;
}
#piulink-demo .vv-custom-set {
    color: #1f2a37;
    font-size: 16px;
    font-weight: 600;
    line-height: 32px;
}
#piulink-demo .vv-text-btn {
    min-height: 0;
    padding: 0;
    border: 0;
    background: transparent;
    color: #2f6fed;
    cursor: pointer;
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
#piulink-demo .vv-piu-meta {
    display: grid;
    grid-template-columns: 64px minmax(0, 1fr);
    gap: 6px 12px;
    align-items: baseline;
}
#piulink-demo .vv-piu-meta strong,
#piulink-demo .vv-piu-meta p {
    margin: 0;
    color: #1f2a37;
    font-size: 14px;
    font-weight: 600;
    overflow-wrap: anywhere;
}
#piulink-demo .vv-piu-meta p {
    font-weight: 500;
}
#piulink-demo .vv-partner-row {
    display: flex;
    align-items: center;
    gap: 8px;
}
#piulink-demo .vv-partner-id {
    position: relative;
    width: 168px;
    flex: 0 0 168px;
}
#piulink-demo .vv-partner-id .vv-field {
    width: 100%;
    box-sizing: border-box;
    padding-right: 34px;
    letter-spacing: 0.04em;
}
#piulink-demo .vv-partner-clear {
    position: absolute;
    top: 50%;
    right: 8px;
    transform: translateY(-50%);
    box-sizing: border-box;
    width: 20px;
    height: 20px;
    min-width: 20px;
    min-height: 20px;
    max-width: 20px;
    max-height: 20px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: #e2e8f0;
    color: #64748b;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    line-height: 0;
    cursor: pointer;
}
#piulink-demo .vv-partner-clear svg {
    display: block;
}
#piulink-demo .vv-partner-clear:hover {
    background: #cbd5e1;
    color: #334155;
}
#piulink-demo .vv-partner-clear:active:not(:disabled) {
    transform: translateY(-50%) scale(.96);
}
#piulink-demo .vv-code-mask {
    position: fixed;
    inset: 0;
    z-index: 40;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(15, 23, 42, 0.28);
}
#piulink-demo .vv-code-dialog {
    width: min(360px, calc(100vw - 48px));
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 18px;
    border-radius: 16px;
    background: #fff;
    box-shadow: 0 16px 40px rgba(15, 23, 42, 0.16);
    box-sizing: border-box;
}
#piulink-demo .vv-code-dialog strong {
    font-size: 16px;
    color: #1f2a37;
}
#piulink-demo .vv-code-dialog .vv-muted { margin: 0; }
#piulink-demo .vv-code-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
}
#piulink-demo .vv-dot {
    width: 7px;
    height: 7px;
    flex: none;
    border-radius: 50%;
    background: #cbd5e1;
}
#piulink-demo .vv-dot.is-on { background: #22c55e; }
#piulink-demo .vv-ctrl-mark {
    width: 22px;
    height: 18px;
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: 1px solid #bfd3f8;
    border-radius: 5px;
    background: #f4f8ff;
    color: #2f6fed;
}
#piulink-demo .vv-pill .vv-dot {
    margin-right: 5px;
}
#piulink-demo .vv-live-banner {
    display: flex;
    align-items: center;
    gap: 12px;
    margin: 0 0 12px;
    padding: 10px 12px;
    border-radius: 12px;
    background: #eaf2ff;
    color: #1d4ed8;
}
#piulink-demo .vv-live-banner-copy {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: baseline;
    gap: 10px;
}
#piulink-demo .vv-live-banner-copy strong {
    font-size: 14px;
}
#piulink-demo .vv-live-banner-copy span {
    color: #3b82f6;
    font-size: 13px;
}
#piulink-demo .vv-live-card {
    margin: 0 0 12px;
    padding: 12px;
    border: 1px solid #e6edf4;
    border-radius: 14px;
    background: #fff;
}
#piulink-demo .vv-live-kicker {
    margin: 0 0 10px;
    color: #94a3b8;
    font-size: 12px;
}
#piulink-demo .vv-live-row {
    display: flex;
    align-items: center;
    gap: 10px;
}
#piulink-demo .vv-live-row + .vv-live-row {
    margin-top: 10px;
}
#piulink-demo .vv-live-avatar {
    width: 36px;
    height: 36px;
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 10px;
    background: #2f6fed;
    color: #fff;
}
#piulink-demo .vv-live-meta {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
}
#piulink-demo .vv-live-meta strong {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: #1f2a37;
    font-size: 14px;
}
#piulink-demo .vv-live-meta em {
    padding: 1px 6px;
    border-radius: 999px;
    background: #eaf2ff;
    color: #2f6fed;
    font-size: 11px;
    font-style: normal;
    font-weight: 650;
}
#piulink-demo .vv-live-meta small {
    color: #64748b;
    font-size: 12px;
}
#piulink-demo .vv-live-ghost {
    flex: none;
    min-height: 30px;
    padding: 0 10px;
    border: 1px solid #d5dee8;
    border-radius: 8px;
    background: #fff;
    color: #334155;
    cursor: pointer;
}
#piulink-demo .vv-preview.is-live {
    align-items: center;
    justify-content: center;
    background:
        radial-gradient(circle at 70% 20%, rgba(47, 111, 237, 0.35), transparent 42%),
        linear-gradient(180deg, #0b1220, #111827 58%, #0f172a);
    cursor: default;
}
#piulink-demo .vv-live-preview {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    width: 100%;
    padding: 28px 20px;
    color: #e2e8f0;
    text-align: center;
}
#piulink-demo .vv-live-preview p {
    margin: 0;
    color: rgba(226, 232, 240, 0.88);
    font-size: 13px;
}
#piulink-demo .vv-live-show {
    min-height: 34px;
    padding: 0 16px;
    border: 0;
    border-radius: 8px;
    background: #2f6fed;
    color: #fff;
    cursor: pointer;
}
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
#piulink-demo .vv-lock-set {
    color: #2f6fed;
    font-size: 13px;
    font-weight: 650;
}
#piulink-demo .vv-lock-card {
    border: 1px solid #e7edf3;
    border-radius: 14px;
    background: #fff;
    overflow: hidden;
}
#piulink-demo .vv-lock-card > .vv-set-row {
    border: 0;
    border-radius: 0;
    background: transparent;
}
#piulink-demo .vv-lock-details {
    border-top: 1px solid #eef2f6;
    background: #f8fafc;
    padding: 2px 0 4px;
}
#piulink-demo .vv-lock-details .vv-set-row {
    min-height: 52px;
    padding: 10px 16px 10px 46px;
    border: 0;
    border-radius: 0;
    background: transparent;
}
#piulink-demo .vv-lock-details .vv-set-row + .vv-set-row {
    border-top: 1px solid #eef2f6;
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
#piulink-demo .vv-title-actions {
    position: absolute;
    right: 124px;
    top: 50%;
    transform: translateY(-50%);
    display: flex;
    align-items: center;
    gap: 2px;
    z-index: 26;
}
#piulink-demo .vv-title-slot { position: relative; }
#piulink-demo .vv-vdd-pop {
    position: absolute;
    top: calc(100% + 8px);
    right: 0;
    z-index: 28;
    width: 240px;
    padding: 12px;
    border: 1px solid #f0d7b0;
    border-radius: 12px;
    background: #fff;
    box-shadow: 0 12px 32px rgba(15, 23, 42, 0.14);
    display: flex;
    flex-direction: column;
    gap: 8px;
}
#piulink-demo .vv-vdd-pop strong {
    color: #9a5b00;
    font-size: 13px;
}
#piulink-demo .vv-vdd-pop p {
    margin: 0;
    color: #5c4a32;
    font-size: 12px;
    line-height: 1.5;
}
#piulink-demo .vv-vdd-install {
    align-self: flex-start;
    border: 0;
    border-radius: 6px;
    padding: 5px 10px;
    background: #c77800;
    color: #fff;
    font-size: 12px;
    cursor: pointer;
}
#piulink-demo .vv-vdd-install:disabled {
    opacity: 0.7;
    cursor: default;
}
#piulink-demo .vv-title-btn {
    box-sizing: border-box;
    width: 32px;
    height: 32px;
    min-width: 32px;
    min-height: 32px;
    padding: 0;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: #64748b;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    position: relative;
}
#piulink-demo .vv-title-btn:hover { background: #f3f6f9; color: #1f2a37; }
#piulink-demo .vv-title-dot {
#piulink-demo .vv-title-btn.vv-vdd-warn-btn { color: #c77800; }
#piulink-demo .vv-title-btn.vv-vdd-warn-btn:hover { background: #fff4e5; color: #9a5b00; }
    position: absolute;
    top: 6px;
    right: 6px;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #ef4444;
}
#piulink-demo .vv-title-dismiss {
    position: fixed;
    inset: 0;
    z-index: 27;
}
#piulink-demo .vv-account-pop,
#piulink-demo .vv-more-pop {
    position: absolute;
    top: calc(100% + 8px);
    right: 0;
    z-index: 28;
    min-width: 220px;
    padding: 8px;
    border: 1px solid #e7edf3;
    border-radius: 12px;
    background: #fff;
    box-shadow: 0 12px 32px rgba(15, 23, 42, 0.14);
    display: flex;
    flex-direction: column;
}
#piulink-demo .vv-account-head {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 8px 10px;
}
#piulink-demo .vv-account-avatar {
    width: 36px;
    height: 36px;
    border-radius: 50%;
    background: #eef4ff;
    color: #2f6fed;
    display: inline-flex;
    align-items: center;
    justify-content: center;
}
#piulink-demo .vv-account-head strong {
    display: block;
    max-width: 160px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: #1f2a37;
    font-size: 14px;
}
#piulink-demo .vv-account-head small { color: #8b95a1; }
#piulink-demo .vv-account-pop button,
#piulink-demo .vv-more-pop button {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    min-height: 36px;
    padding: 0 10px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: #1f2a37;
    text-align: left;
    cursor: pointer;
}
#piulink-demo .vv-account-pop button:hover,
#piulink-demo .vv-more-pop button:hover { background: #f4f7fb; }
#piulink-demo .vv-more-pop button span { flex: 1; }
#piulink-demo .vv-more-pop em {
    font-style: normal;
    padding: 1px 6px;
    border-radius: 999px;
    background: #ef4444;
    color: #fff;
    font-size: 11px;
}
#piulink-demo .vv-more-note {
    margin: 4px 10px 6px;
    color: #8b95a1;
    font-size: 12px;
}
#piulink-demo.is-client-locked #p-titlebar.v6-top {
    position: relative;
    z-index: 30;
}
#piulink-demo.is-client-locked .v6-brand-wrap,
#piulink-demo.is-client-locked .v6-mainnav,
#piulink-demo.is-client-locked .v6-topacts {
    visibility: hidden;
    pointer-events: none;
}
#piulink-demo .vv-lock-screen {
    position: fixed;
    inset: 0;
    z-index: 24;
    background: linear-gradient(180deg, #f4f8ff 0%, #ffffff 46%);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 18px;
    padding: 32px;
    box-sizing: border-box;
}
#piulink-demo .vv-lock-brand {
    position: absolute;
    top: 16px;
    left: 18px;
    display: flex;
    align-items: center;
    gap: 8px;
    color: #1f2a37;
    font-weight: 650;
}
#piulink-demo .vv-lock-hero {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    text-align: center;
}
#piulink-demo .vv-lock-shield {
    width: 92px;
    height: 92px;
    border-radius: 28px;
    background: #fff;
    color: #2f6fed;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    box-shadow: 0 10px 30px rgba(47, 111, 237, 0.12);
}
#piulink-demo .vv-lock-screen h1 {
    margin: 8px 0 0;
    font-size: 28px;
    color: #1f2a37;
}
#piulink-demo .vv-lock-screen p { margin: 0; color: #64748b; }
#piulink-demo .vv-lock-account {
    margin-top: 28px !important;
    font-size: 28px;
    letter-spacing: 0.04em;
    color: #1f2a37 !important;
    font-weight: 700;
}
#piulink-demo .vv-lock-form {
    width: min(420px, 100%);
    display: flex;
    flex-direction: column;
    gap: 14px;
}
#piulink-demo .vv-lock-field {
    display: flex;
    align-items: center;
    border-bottom: 1px solid #d7dee7;
}
#piulink-demo .vv-lock-field input {
    flex: 1;
    min-height: 42px;
    border: 0;
    background: transparent;
    font-size: 18px;
    letter-spacing: 0.18em;
    outline: none;
}
#piulink-demo .vv-lock-field input::-ms-reveal,
#piulink-demo .vv-lock-field input::-ms-clear {
    display: none;
    width: 0;
    height: 0;
}
#piulink-demo .vv-lock-field.is-account input { letter-spacing: 0.02em; }
#piulink-demo .vv-lock-eye {
    width: 32px;
    height: 32px;
    min-width: 32px;
    min-height: 32px;
    border: 0;
    background: transparent;
    color: #94a3b8;
    cursor: pointer;
}
#piulink-demo .vv-lock-primary {
    min-width: 280px;
    min-height: 44px;
    border: 0;
    border-radius: 8px;
    background: #2f6fed;
    color: #fff;
    font-size: 16px;
    cursor: pointer;
}
#piulink-demo .vv-lock-error { color: #b42318 !important; }
#piulink-demo .vv-lock-alt {
    border: 0;
    background: transparent;
    color: #2f6fed;
    font-size: 14px;
    cursor: pointer;
    min-height: 32px;
}
#piulink-demo .vv-more-mask {
    position: fixed;
    inset: 0;
    z-index: 23;
    background: rgba(15, 23, 42, 0.28);
    display: flex;
    align-items: center;
    justify-content: center;
}
#piulink-demo .vv-more-dialog {
    width: min(420px, calc(100% - 48px));
    padding: 20px;
    border-radius: 16px;
    background: #fff;
    display: flex;
    flex-direction: column;
    gap: 10px;
    box-shadow: 0 18px 40px rgba(15, 23, 42, 0.18);
}
#piulink-demo .vv-more-dialog strong { font-size: 18px; color: #1f2a37; }
#piulink-demo .vv-more-dialog p { margin: 0; color: #334155; line-height: 1.5; }
#piulink-demo .vv-about-versions {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin-top: 2px;
}
#piulink-demo .vv-about-versions p {
    color: #64748b;
    font-size: 13px;
}
#piulink-demo .vv-more-dialog .vv-field { width: 100%; box-sizing: border-box; }
#piulink-demo .vv-subpage { height: 100%; display: flex; flex-direction: column; }
#piulink-demo .vv-back {
    align-self: flex-start;
    margin: 12px 16px 0;
    border: 0;
    background: transparent;
    color: #2f6fed;
    cursor: pointer;
}
#piulink-demo .vv-more-theme {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin-top: 4px;
    padding: 8px 10px 4px;
    border-top: 1px solid #eef2f6;
    color: #334155;
    font-size: 13px;
}
#piulink-demo .vv-theme-seg {
    display: inline-flex;
    padding: 2px;
    border-radius: 8px;
    background: #f3f6f9;
    border: 1px solid #e3eaf1;
}
#piulink-demo .vv-more-pop .vv-theme-seg button {
    width: auto;
    min-height: 26px;
    padding: 0 10px;
    border-radius: 6px;
    color: #64748b;
    font-size: 12px;
    font-weight: 650;
}
#piulink-demo .vv-more-pop .vv-theme-seg button.is-active {
    background: #fff;
    color: #1f2a37;
    box-shadow: 0 1px 2px rgba(15, 23, 42, 0.08);
}
#piulink-demo[data-piu-theme="dark"].is-vv-mode #p-window,
#piulink-demo[data-piu-theme="dark"].is-vv-mode #p-home,
#piulink-demo[data-piu-theme="dark"] .vv-app,
#piulink-demo[data-piu-theme="dark"] .vv-main {
    background: #121820;
    color: #e6edf5;
}
#piulink-demo[data-piu-theme="dark"].is-vv-mode #p-titlebar.v6-top {
    background: #171e27 !important;
    border-bottom-color: #2a3441 !important;
}
#piulink-demo[data-piu-theme="dark"].is-vv-mode .v6-brand-btn,
#piulink-demo[data-piu-theme="dark"] .vv-login-brand h1,
#piulink-demo[data-piu-theme="dark"] .vv-stage-head h1,
#piulink-demo[data-piu-theme="dark"] .vv-settings h1,
#piulink-demo[data-piu-theme="dark"] .vv-all h1,
#piulink-demo[data-piu-theme="dark"] .vv-assist h1,
#piulink-demo[data-piu-theme="dark"] .vv-device-code,
#piulink-demo[data-piu-theme="dark"] .vv-assist-code,
#piulink-demo[data-piu-theme="dark"] .vv-custom-set,
#piulink-demo[data-piu-theme="dark"] .vv-set-copy strong,
#piulink-demo[data-piu-theme="dark"] .vv-key-row,
#piulink-demo[data-piu-theme="dark"] .vv-account-head strong,
#piulink-demo[data-piu-theme="dark"] .vv-more-dialog strong,
#piulink-demo[data-piu-theme="dark"] .vv-code-dialog strong,
#piulink-demo[data-piu-theme="dark"] .vv-lock-screen h1,
#piulink-demo[data-piu-theme="dark"] .vv-lock-brand,
#piulink-demo[data-piu-theme="dark"] .vv-lock-account {
    color: #e6edf5 !important;
}
#piulink-demo[data-piu-theme="dark"].is-vv-mode .v6-mode-seg,
#piulink-demo[data-piu-theme="dark"] .vv-assist-seg,
#piulink-demo[data-piu-theme="dark"] .vv-theme-seg {
    background: #222b36;
    border-color: #334155;
}
#piulink-demo[data-piu-theme="dark"].is-vv-mode .v6-mode-seg button.is-active,
#piulink-demo[data-piu-theme="dark"] .vv-assist-seg button.is-active,
#piulink-demo[data-piu-theme="dark"] .vv-more-pop .vv-theme-seg button.is-active {
    background: #2c3846;
    color: #f8fafc;
}
#piulink-demo[data-piu-theme="dark"] .vv-side {
    background: #171e27;
    border-right-color: #2a3441;
}
#piulink-demo[data-piu-theme="dark"] .vv-side-head,
#piulink-demo[data-piu-theme="dark"] .vv-side-group,
#piulink-demo[data-piu-theme="dark"] .vv-side-item,
#piulink-demo[data-piu-theme="dark"] .vv-set-row,
#piulink-demo[data-piu-theme="dark"] .vv-all-card,
#piulink-demo[data-piu-theme="dark"] .vv-action,
#piulink-demo[data-piu-theme="dark"] .vv-quick h2,
#piulink-demo[data-piu-theme="dark"] .vv-more-dialog p,
#piulink-demo[data-piu-theme="dark"] .vv-about-versions p,
#piulink-demo[data-piu-theme="dark"] .vv-more-theme {
    color: #d5dee8;
}
#piulink-demo[data-piu-theme="dark"] .vv-side-group.is-active {
    background: #1d334d;
    color: #93c5fd;
}
#piulink-demo[data-piu-theme="dark"] .vv-side-item.is-active {
    background: #1d334d;
    color: #93c5fd;
}
#piulink-demo[data-piu-theme="dark"] .vv-side-foot,
#piulink-demo[data-piu-theme="dark"] .vv-set-tabs,
#piulink-demo[data-piu-theme="dark"] .vv-more-theme {
    border-color: #2a3441;
}
#piulink-demo[data-piu-theme="dark"] .vv-assist-panel {
    background: #1b232d;
    border-color: #334155;
    box-shadow: none;
}
#piulink-demo[data-piu-theme="dark"] .vv-assist-panel > strong {
    color: #e6edf5;
}
#piulink-demo[data-piu-theme="dark"] .vv-piu-meta strong,
#piulink-demo[data-piu-theme="dark"] .vv-piu-meta p {
    color: #e6edf5;
}
#piulink-demo[data-piu-theme="dark"] .vv-lock-card {
    background: #1b232d;
    border-color: #334155;
}
#piulink-demo[data-piu-theme="dark"] .vv-lock-details {
    background: #171e27;
    border-top-color: #2a3441;
}
#piulink-demo[data-piu-theme="dark"] .vv-lock-details .vv-set-row + .vv-set-row {
    border-top-color: #2a3441;
}
#piulink-demo[data-piu-theme="dark"] .vv-login-card,
#piulink-demo[data-piu-theme="dark"] .vv-set-row,
#piulink-demo[data-piu-theme="dark"] .vv-key-card,
#piulink-demo[data-piu-theme="dark"] .vv-all-card,
#piulink-demo[data-piu-theme="dark"] .vv-quick-card,
#piulink-demo[data-piu-theme="dark"] .vv-account-pop,
#piulink-demo[data-piu-theme="dark"] .vv-more-pop,
#piulink-demo[data-piu-theme="dark"] .vv-refresh-pop,
#piulink-demo[data-piu-theme="dark"] .vv-refresh-fly,
#piulink-demo[data-piu-theme="dark"] .vv-verify-pop,
#piulink-demo[data-piu-theme="dark"] .vv-more-dialog,
#piulink-demo[data-piu-theme="dark"] .vv-code-dialog,
#piulink-demo[data-piu-theme="dark"] .vv-round-btn,
#piulink-demo[data-piu-theme="dark"] .vv-share-copy,
#piulink-demo[data-piu-theme="dark"] .vv-qr-frame,
#piulink-demo[data-piu-theme="dark"] .vv-qr-wait {
    background: #1b232d;
    border-color: #334155;
    color: #e6edf5;
}
#piulink-demo[data-piu-theme="dark"] .vv-field,
#piulink-demo[data-piu-theme="dark"] .vv-set-select,
#piulink-demo[data-piu-theme="dark"] .vv-area,
#piulink-demo[data-piu-theme="dark"] .vv-btn,
#piulink-demo[data-piu-theme="dark"] .vv-invite,
#piulink-demo[data-piu-theme="dark"] .vv-actions,
#piulink-demo[data-piu-theme="dark"] .vv-preview.is-local,
#piulink-demo[data-piu-theme="dark"] .vv-key-sub {
    background: #222b36;
    border-color: #334155;
    color: #e6edf5;
}
#piulink-demo[data-piu-theme="dark"] .vv-btn-primary {
    background: #2f6fed;
    border-color: #2f6fed;
    color: #fff;
}
#piulink-demo[data-piu-theme="dark"] .vv-muted,
#piulink-demo[data-piu-theme="dark"] .vv-status,
#piulink-demo[data-piu-theme="dark"] .vv-login-brand p,
#piulink-demo[data-piu-theme="dark"] .vv-login-card label,
#piulink-demo[data-piu-theme="dark"] .vv-side-empty,
#piulink-demo[data-piu-theme="dark"] .vv-assist-toggle,
#piulink-demo[data-piu-theme="dark"] .vv-assist-kicker,
#piulink-demo[data-piu-theme="dark"] .vv-device-share-label,
#piulink-demo[data-piu-theme="dark"] .vv-refresh-hint,
#piulink-demo[data-piu-theme="dark"] .vv-verify-trigger,
#piulink-demo[data-piu-theme="dark"] .vv-set-copy small,
#piulink-demo[data-piu-theme="dark"] .vv-set-state,
#piulink-demo[data-piu-theme="dark"] .vv-set-tab,
#piulink-demo[data-piu-theme="dark"] .vv-banner,
#piulink-demo[data-piu-theme="dark"] .vv-pill,
#piulink-demo[data-piu-theme="dark"] .vv-preview.is-local p,
#piulink-demo[data-piu-theme="dark"] .vv-all-card small,
#piulink-demo[data-piu-theme="dark"] .vv-quick-card,
#piulink-demo[data-piu-theme="dark"] .vv-key-note,
#piulink-demo[data-piu-theme="dark"] .vv-account-head small,
#piulink-demo[data-piu-theme="dark"] .vv-more-note,
#piulink-demo[data-piu-theme="dark"] .vv-lock-screen p,
#piulink-demo[data-piu-theme="dark"].is-vv-mode .p-icon-button,
#piulink-demo[data-piu-theme="dark"] .vv-title-btn,
#piulink-demo[data-piu-theme="dark"] .vv-title-btn,
#piulink-demo[data-piu-theme="dark"] .vv-icon-btn {
    color: #9aabbd;
}
#piulink-demo[data-piu-theme="dark"] .vv-title-btn.vv-vdd-warn-btn { color: #f0c27a; }
#piulink-demo[data-piu-theme="dark"] .vv-title-btn.vv-vdd-warn-btn:hover { background: #3a2a12; color: #f6d7a4; }
#piulink-demo[data-piu-theme="dark"] .vv-vdd-pop {
    background: #1c2430;
    border-color: #5a4524;
}
#piulink-demo[data-piu-theme="dark"] .vv-vdd-pop strong { color: #f0c27a; }
#piulink-demo[data-piu-theme="dark"] .vv-vdd-pop p { color: #d7c3a4; }
#piulink-demo[data-piu-theme="dark"] .vv-pill { background: #2a3441; }
#piulink-demo[data-piu-theme="dark"] .vv-account-pop button,
#piulink-demo[data-piu-theme="dark"] .vv-more-pop button,
#piulink-demo[data-piu-theme="dark"] .vv-refresh-pop button,
#piulink-demo[data-piu-theme="dark"] .vv-refresh-fly button,
#piulink-demo[data-piu-theme="dark"] .vv-verify-pop button {
    color: #e6edf5;
}
#piulink-demo[data-piu-theme="dark"] .vv-account-pop button:hover,
#piulink-demo[data-piu-theme="dark"] .vv-more-pop button:hover,
#piulink-demo[data-piu-theme="dark"] .vv-refresh-pop button:hover,
#piulink-demo[data-piu-theme="dark"] .vv-refresh-pop button.is-active,
#piulink-demo[data-piu-theme="dark"] .vv-refresh-fly button:hover,
#piulink-demo[data-piu-theme="dark"] .vv-refresh-fly button.is-active,
#piulink-demo[data-piu-theme="dark"] .vv-verify-pop button:hover,
#piulink-demo[data-piu-theme="dark"] .vv-verify-pop button.is-active,
#piulink-demo[data-piu-theme="dark"] .vv-title-btn:hover,
#piulink-demo[data-piu-theme="dark"] .vv-action:hover:not(:disabled),
#piulink-demo[data-piu-theme="dark"] .vv-round-btn:hover {
    background: #2a3441;
    color: #f8fafc;
}
#piulink-demo[data-piu-theme="dark"] .vv-verify-dot { background: #e6edf5; }
#piulink-demo[data-piu-theme="dark"] .vv-partner-clear { background: #334155; color: #cbd5e1; }
#piulink-demo[data-piu-theme="dark"] .vv-keycap { background: #1d334d; }
#piulink-demo[data-piu-theme="dark"] .vv-lock-screen {
    background: linear-gradient(180deg, #152033 0%, #121820 46%);
}
#piulink-demo[data-piu-theme="dark"] .vv-lock-shield {
    background: #1b232d;
    box-shadow: none;
}
#piulink-demo[data-piu-theme="dark"] .vv-lock-field { border-bottom-color: #334155; }
#piulink-demo[data-piu-theme="dark"] .vv-lock-field input { color: #e6edf5; }
#piulink-demo[data-piu-theme="dark"] .vv-lock-alt { color: #8cb4ff; }
#piulink-demo[data-piu-theme="dark"] .vv-switch { background: #3b4756; }
#piulink-demo[data-piu-theme="dark"] .vv-switch:checked { background: #2f6fed; }
#piulink-demo[data-piu-theme="dark"] .vv-ctrl-mark {
    background: #1d334d;
    border-color: #34527a;
    color: #93c5fd;
}
#piulink-demo[data-piu-theme="dark"] .vv-live-banner {
    background: #1d334d;
    color: #93c5fd;
}
#piulink-demo[data-piu-theme="dark"] .vv-live-banner-copy span { color: #8cb4ff; }
#piulink-demo[data-piu-theme="dark"] .vv-live-card,
#piulink-demo[data-piu-theme="dark"] .vv-live-ghost {
    background: #1b232d;
    border-color: #334155;
    color: #e6edf5;
}
#piulink-demo[data-piu-theme="dark"] .vv-live-meta strong { color: #e6edf5; }
#piulink-demo[data-piu-theme="dark"] .vv-live-meta em {
    background: #1d334d;
    color: #93c5fd;
}
"#;
