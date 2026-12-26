use dioxus::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crate::commands::{Action, Backend, Reply};

use super::state::{save_product_mode, ProductMode};
use super::super::actions::{announce, spawn_load_devices, start_stream, start_stream_view};
use super::super::state::MatteUiState;
use super::super::types::UiEvent;

#[derive(Clone)]
pub(crate) enum VvRemoteEvent {
    AccountFinished {
        status: String,
        email: String,
        logged_in: bool,
        hosts: Vec<crate::vvyc::CloudHost>,
        error: Option<String>,
        reload_devices: bool,
    },
    ConnectPrepared {
        host_id: String,
        host: Option<crate::vvyc::CloudHost>,
        target: String,
        error: Option<String>,
        intent: super::state::VvIntent,
    },
    AutostartFinished {
        auto_start: bool,
        error: Option<String>,
    },
    PiuSaved {
        device: Option<crate::commands::Device>,
        error: Option<String>,
        connect: bool,
    },
    PiuDiscovered {
        devices: Vec<crate::commands::Device>,
        reachable: Vec<String>,
        error: Option<String>,
    },
    LanPresence {
        discovered: Vec<crate::commands::Device>,
        reachable: Vec<String>,
    },
    PasswordRevealed {
        password: Option<String>,
        error: Option<String>,
    },
    HostNotice {
        status: String,
    },
    SelfPublished {
        device_code: String,
        error: Option<String>,
    },
    HostsRefreshed {
        hosts: Vec<crate::vvyc::CloudHost>,
    },
    AssistCodeRotated {
        code: String,
    },
    AssistSessionBusy {
        busy: bool,
    },
    PiuQrImported {
        address: Option<String>,
        status: String,
    },
    WindowMinimized,
}

static PRESENCE_LOOP: AtomicBool = AtomicBool::new(false);

pub(crate) fn set_shared_theme(mut state: Signal<MatteUiState>, dark: bool) {
    let theme = if dark {
        crate::settings::MatteTheme::Dark
    } else {
        crate::settings::MatteTheme::Light
    };
    state.write().matte_theme = theme;
    if let Err(err) = crate::settings::save_matte_theme(theme) {
        state.write().vv.status = err;
    }
}

pub(crate) fn switch_product_mode(mut state: Signal<MatteUiState>, mode: ProductMode) {
    {
        let mut st = state.write();
        if st.vv.client_locked || st.vv.product_mode == mode {
            return;
        }
        st.vv.product_mode = mode;
        st.menu_open = false;
        st.settings_menu_open = false;
        st.vv.account_menu_open = false;
        st.vv.more_menu_open = false;
        st.vv.vdd_warn_open = false;
        st.vv.more_page = None;
        st.navigate_back_home();
    }
    save_product_mode(mode);
    if mode == ProductMode::VvRemote && crate::vvyc::load_session().is_some() {
        spawn_account_sync(state);
        ensure_presence_loop(state);
    }
}

pub(crate) fn spawn_account_auth(mut state: Signal<MatteUiState>, register: bool) {
    if state.read().vv.busy {
        return;
    }
    spawn(async move {
        let (server, email, password) = read_account_form(state).await;
        let (server, email, password, tx) = {
            let mut st = state.write();
            if st.vv.busy {
                return;
            }
            st.vv.server = server.clone();
            st.vv.email = email.clone();
            st.vv.password = password.clone();
            if email.trim().is_empty() || password.is_empty() {
                st.vv.status = "请填写邮箱和密码。".into();
                return;
            }
            st.vv.busy = true;
            st.vv.status = if register {
                "正在注册…".into()
            } else {
                "正在登录…".into()
            };
            (
                server.trim().trim_end_matches('/').to_string(),
                email.trim().to_string(),
                password,
                st.tx.clone(),
            )
        };
        std::thread::spawn(move || {
            let result = crate::vvyc::authenticate(&server, &email, &password, register).and_then(|session| {
                let _ = crate::vvyc::publish_self(&session);
                let saved = crate::vvyc::sync_hosts(&session).unwrap_or(0);
                let hosts = crate::vvyc::list_hosts(&session).unwrap_or_default();
                Ok((session, saved, hosts))
            });
            let event = match result {
                Ok((session, saved, hosts)) => VvRemoteEvent::AccountFinished {
                    status: format!("已登录 {}，同步了 {saved} 台设备。", session.email),
                    email: session.email,
                    logged_in: true,
                    hosts,
                    error: None,
                    reload_devices: true,
                },
                Err(err) => VvRemoteEvent::AccountFinished {
                    status: err.clone(),
                    email,
                    logged_in: false,
                    hosts: Vec::new(),
                    error: Some(err),
                    reload_devices: false,
                },
            };
            let _ = tx.send(UiEvent::Vv(event));
        });
    });
}

pub(crate) async fn read_dom_field(id: &str, fallback: String) -> String {
    let id_json = serde_json::to_string(id).unwrap_or_else(|_| "\"\"".into());
    let script = format!(
        r#"
        const el = document.getElementById({id_json});
        dioxus.send({{ ok: Boolean(el), value: el ? el.value : "" }});
        "#
    );
    let mut eval = dioxus::document::eval(&script);
    match eval.recv::<serde_json::Value>().await {
        Ok(value) if value.get("ok").and_then(|v| v.as_bool()) == Some(true) => value
            .get("value")
            .and_then(|v| v.as_str())
            .unwrap_or(&fallback)
            .to_string(),
        _ => fallback,
    }
}

async fn read_account_form(state: Signal<MatteUiState>) -> (String, String, String) {
    let fallback = {
        let st = state.read();
        (
            st.vv.server.clone(),
            st.vv.email.clone(),
            st.vv.password.clone(),
        )
    };
    let mut eval = dioxus::document::eval(
        r#"
        const server = document.getElementById("vvyc-account-server");
        const email = document.getElementById("vvyc-account-email");
        const password = document.getElementById("vvyc-account-password");
        dioxus.send({
            ok: Boolean(server && email),
            server: server ? server.value : "",
            email: email ? email.value : "",
            password: password ? password.value : ""
        });
        "#,
    );
    match eval.recv::<serde_json::Value>().await {
        Ok(value) if value.get("ok").and_then(|v| v.as_bool()) == Some(true) => (
            value
                .get("server")
                .and_then(|v| v.as_str())
                .unwrap_or(&fallback.0)
                .to_string(),
            value
                .get("email")
                .and_then(|v| v.as_str())
                .unwrap_or(&fallback.1)
                .to_string(),
            value
                .get("password")
                .and_then(|v| v.as_str())
                .unwrap_or(&fallback.2)
                .to_string(),
        ),
        _ => fallback,
    }
}

pub(crate) fn spawn_account_sync(mut state: Signal<MatteUiState>) {
    let tx = {
        let mut st = state.write();
        if st.vv.busy {
            return;
        }
        st.vv.busy = true;
        st.vv.status = "正在同步账号设备…".into();
        st.tx.clone()
    };
    std::thread::spawn(move || {
        let result = crate::vvyc::load_session()
            .ok_or_else(|| "请先登录。".to_string())
            .and_then(|session| {
                let _ = crate::vvyc::publish_self(&session);
                let saved = crate::vvyc::sync_hosts(&session)?;
                let hosts = crate::vvyc::list_hosts(&session)?;
                Ok((session.email, saved, hosts))
            });
        let event = match result {
            Ok((email, saved, hosts)) => VvRemoteEvent::AccountFinished {
                status: format!("已同步 {saved} 台设备。"),
                email,
                logged_in: true,
                hosts,
                error: None,
                reload_devices: true,
            },
            Err(err) => VvRemoteEvent::AccountFinished {
                status: err.clone(),
                email: String::new(),
                logged_in: crate::vvyc::load_session().is_some(),
                hosts: Vec::new(),
                error: Some(err),
                reload_devices: false,
            },
        };
        let _ = tx.send(UiEvent::Vv(event));
    });
}

pub(crate) fn spawn_vv_action(
    mut state: Signal<MatteUiState>,
    host: crate::vvyc::CloudHost,
    intent: super::state::VvIntent,
) {
    if intent == super::state::VvIntent::Control {
        let live_target = {
            let st = state.read();
            vv_id_stream_target(&st, &host.id).filter(|target| {
                st.live_stream_for_target(target)
                    .is_some_and(|entry| entry.reconfigure.is_ready())
            })
        };
        if let Some(target) = live_target {
            show_vv_remote_window(state, target);
            return;
        }
    }
    let tx = {
        let mut st = state.write();
        if st.vv.busy || st.busy || st.connecting {
            return;
        }
        st.vv.busy = true;
        st.vv.status = match intent {
            super::state::VvIntent::Files => format!("正在准备 {} 的文件传输…", host.name),
            super::state::VvIntent::Terminal => format!("正在准备 {} 的终端…", host.name),
            super::state::VvIntent::View => format!("正在打开 {} 的观看模式…", host.name),
            super::state::VvIntent::Control => format!("正在连接 {}…", host.name),
        };
        st.tx.clone()
    };
    let host_id = host.id.clone();
    std::thread::spawn(move || {
        let result = crate::vvyc::load_session()
            .ok_or_else(|| "请先登录。".to_string())
            .and_then(|session| crate::vvyc::prepare_cloud_host(&session, &host))
            .and_then(|input| find_saved_target(&host.name, &input));
        let event = match result {
            Ok(target) => VvRemoteEvent::ConnectPrepared {
                host_id,
                host: Some(host),
                target,
                error: None,
                intent,
            },
            Err(err) => VvRemoteEvent::ConnectPrepared {
                host_id,
                host: Some(host),
                target: String::new(),
                error: Some(err),
                intent,
            },
        };
        let _ = tx.send(UiEvent::Vv(event));
    });
}

pub(crate) fn close_vv_title_menus(st: &mut MatteUiState) {
    st.vv.account_menu_open = false;
    st.vv.more_menu_open = false;
    st.vv.vdd_warn_open = false;
}

pub(crate) fn open_settings(mut state: Signal<MatteUiState>) {
    let mut st = state.write();
    close_vv_title_menus(&mut st);
    st.vv.pane = super::state::VvPane::Settings;
    st.vv.login_gate = !st.vv.logged_in;
    st.vv.client_lock_enabled = super::state::client_lock_enabled();
    st.vv.client_lock_configured = super::state::client_lock_configured();
    st.vv.lock_current.clear();
    st.vv.revealed_password.clear();
    st.draft_settings = crate::devices::load_default_stream_settings();
    st.extra_connect_ports = crate::devices::extra_connect_ports();
    st.custom_port_input.clear();
    st.custom_port_error.clear();
    st.rendezvous_servers_input = crate::devices::load_rendezvous_servers().join("\n");
    st.rendezvous_servers_error.clear();
    st.rendezvous_servers_feedback.clear();
    let engine = crate::settings::load_host_engine_config();
    st.host_engine_fec_input = engine.fec_percentage.to_string();
    st.host_engine_ping_input = engine.ping_timeout.to_string();
    st.host_engine_cfg = engine;
    st.host_engine_error.clear();
    if !st.host_port_dirty {
        let port = if st.local_host.host_port == 0 {
            crate::devices::DEFAULT_PORT
        } else {
            st.local_host.host_port
        };
        st.host_port_input = port.to_string();
        st.host_port_custom_enabled = port != crate::devices::DEFAULT_PORT;
        st.host_port_error.clear();
    }
    if !st.host_file_inbox_dirty {
        st.host_file_inbox_input = if !st.local_host.file_inbox.trim().is_empty() {
            st.local_host.file_inbox.clone()
        } else {
            crate::settings::load_shared_file_inbox()
        };
    }
}

pub(crate) fn persist_shared_stream_flag(
    mut state: Signal<MatteUiState>,
    update: impl FnOnce(&mut crate::commands::StreamSettings),
) -> Result<(), String> {
    let settings = {
        let mut st = state.write();
        update(&mut st.draft_settings);
        st.draft_settings.clone()
    };
    crate::devices::save_default_stream_settings(&settings)
}

pub(crate) fn spawn_shared_autostart(mut state: Signal<MatteUiState>, enabled: bool) {
    let (exe, tx) = {
        let mut st = state.write();
        if st.local_host_busy {
            return;
        }
        st.local_host_busy = true;
        (st.exe_path.clone(), st.tx.clone())
    };
    std::thread::spawn(move || {
        let event = match crate::settings::set_shared_autostart(&exe, enabled) {
            Ok(auto_start) => VvRemoteEvent::AutostartFinished {
                auto_start,
                error: None,
            },
            Err(err) => VvRemoteEvent::AutostartFinished {
                auto_start: crate::settings::client_autostart_enabled(),
                error: Some(err),
            },
        };
        let _ = tx.send(UiEvent::Vv(event));
    });
}

pub(crate) fn select_piu_device(mut state: Signal<MatteUiState>, target: String) {
    let mut st = state.write();
    st.selected_id = target.clone();
    st.sync_draft_from_selected();
    st.vv.select_device(super::state::piu_device_id(&target));
    st.vv.login_gate = false;
}

pub(crate) fn open_piu_files(mut state: Signal<MatteUiState>, target: String) {
    select_piu_device(state, target.clone());
    let mut st = state.write();
    st.navigate_to_modal(super::super::types::ModalKind::Transfer);
    st.vv.status = "已打开文件传输。".into();
}

pub(crate) fn open_piu_terminal(mut state: Signal<MatteUiState>, target: String) {
    select_piu_device(state, target.clone());
    let host = crate::devices::Endpoint::parse_persisted(&target)
        .map(|endpoint| endpoint.host)
        .unwrap_or_default();
    let mut st = state.write();
    if st.open_ssh_device(&target) {
        st.ssh_host = host;
        st.ssh_port = "22".into();
        st.ssh_user = std::env::var("USERNAME").unwrap_or_default();
    }
    st.vv.status = "已打开终端。".into();
}

pub(crate) fn spawn_piu_save(
    mut state: Signal<MatteUiState>,
    name: String,
    input: String,
    connect: bool,
) {
    let input = input.trim().to_string();
    if input.is_empty() || input.contains(['\r', '\n']) {
        state.write().vv.status = "请输入有效的邀请链接或地址。".into();
        return;
    }
    let name = if name.trim().is_empty() {
        if input.contains("://") {
            "协助设备".into()
        } else {
            input.split(':').next().unwrap_or("PiuLink 设备").to_string()
        }
    } else {
        name.trim().to_string()
    };
    let (tx, cancel, serial) = {
        let mut st = state.write();
        if st.vv.busy || st.busy || st.connecting {
            return;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        st.active_cancel = Some(cancel.clone());
        st.busy = true;
        st.vv.busy = true;
        st.error.clear();
        st.connect_serial = st.connect_serial.wrapping_add(1);
        st.connection_text = "正在保存 PiuLink 设备…".into();
        st.vv.status = if connect {
            "正在添加并连接设备…".into()
        } else {
            "正在添加设备…".into()
        };
        (st.tx.clone(), cancel, st.connect_serial)
    };
    std::thread::spawn(move || {
        let prompt_tx = tx.clone();
        let result = Backend::call(Action::Save(name, input), &cancel, move |prompt, answer| {
            let _ = prompt_tx.send(super::super::types::UiEvent::Prompt(serial, prompt, answer));
        });
        let event = match result {
            Ok(Reply::Saved(device)) => VvRemoteEvent::PiuSaved {
                device: Some(device),
                error: None,
                connect,
            },
            Ok(Reply::Cancelled) | Err(_) if cancel.load(Ordering::Acquire) => VvRemoteEvent::PiuSaved {
                device: None,
                error: Some("已取消。".into()),
                connect,
            },
            Ok(_) => VvRemoteEvent::PiuSaved {
                device: None,
                error: Some("设备保存失败。".into()),
                connect,
            },
            Err(err) => VvRemoteEvent::PiuSaved {
                device: None,
                error: Some(err),
                connect,
            },
        };
        let _ = tx.send(super::super::types::UiEvent::Vv(event));
    });
}

pub(crate) fn spawn_piu_pick_image(mut state: Signal<MatteUiState>) {
    let tx = {
        let mut st = state.write();
        if st.vv.busy || st.busy || st.connecting || st.qr_import_busy {
            return;
        }
        st.qr_import_busy = true;
        st.vv.status = "正在选择图片…".into();
        st.tx.clone()
    };
    std::thread::spawn(move || {
        let cancel = AtomicBool::new(false);
        let (address, status) = match unsafe { crate::window::qr_import::pick_image(std::ptr::null_mut()) }
        {
            Ok(Some(path)) => match crate::window::qr_import::import_image(&path, &cancel) {
                Ok(crate::window::qr_import::Import::Invitation(addr)) => (
                    Some(addr.to_string()),
                    "已识别邀请二维码，可保存并连接。".to_string(),
                ),
                Ok(crate::window::qr_import::Import::Presentation { .. }) => (
                    None,
                    "这张图片不是 PiuLink 设备邀请。".to_string(),
                ),
                Ok(crate::window::qr_import::Import::Cancelled) => (None, String::new()),
                Err(err) => (None, err.to_string()),
            },
            Ok(None) => (None, String::new()),
            Err(err) => (None, err.to_string()),
        };
        let _ = tx.send(super::super::types::UiEvent::Vv(VvRemoteEvent::PiuQrImported {
            address,
            status,
        }));
    });
}

pub(crate) fn spawn_piu_discover(mut state: Signal<MatteUiState>) {
    let (tx, cancel) = {
        let mut st = state.write();
        if st.vv.busy || st.busy {
            return;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        st.active_cancel = Some(cancel.clone());
        st.busy = true;
        st.vv.busy = true;
        st.vv.status = "正在搜索局域网里的 PiuLink 设备…".into();
        (st.tx.clone(), cancel)
    };
    std::thread::spawn(move || {
        let event = match scan_lan_presence(&cancel) {
            Ok((devices, reachable)) => VvRemoteEvent::PiuDiscovered {
                devices,
                reachable,
                error: None,
            },
            Err(err) => VvRemoteEvent::PiuDiscovered {
                devices: Vec::new(),
                reachable: Vec::new(),
                error: Some(err),
            },
        };
        let _ = tx.send(super::super::types::UiEvent::Vv(event));
    });
}

pub(crate) fn spawn_publish_self(state: Signal<MatteUiState>) {
    if crate::vvyc::load_session().is_none() {
        return;
    }
    let tx = state.read().tx.clone();
    std::thread::spawn(move || {
        let event = match crate::vvyc::load_session() {
            Some(session) => {
                match crate::vvyc::publish_self(&session) {
                    Ok(host) => VvRemoteEvent::SelfPublished {
                        device_code: host.device_code,
                        error: None,
                    },
                    Err(err) if err.contains("本机被控服务未运行") => VvRemoteEvent::SelfPublished {
                        device_code: String::new(),
                        error: None,
                    },
                    Err(err) => VvRemoteEvent::SelfPublished {
                        device_code: String::new(),
                        error: Some(err),
                    },
                }
            }
            None => VvRemoteEvent::SelfPublished {
                device_code: String::new(),
                error: Some("请先登录。".into()),
            },
        };
        let _ = tx.send(super::super::types::UiEvent::Vv(event));
    });
}

pub(crate) fn ensure_presence_loop(state: Signal<MatteUiState>) {
    if PRESENCE_LOOP.swap(true, Ordering::SeqCst) {
        return;
    }
    let tx = state.read().tx.clone();
    std::thread::spawn(move || {
        let mut session_busy = false;
        let mut last_publish = std::time::Instant::now();
        let mut last_lan = std::time::Instant::now()
            .checked_sub(Duration::from_secs(15))
            .unwrap_or_else(std::time::Instant::now);
        publish_lan_presence(&tx);
        loop {
            std::thread::sleep(Duration::from_secs(2));
            if last_lan.elapsed() >= Duration::from_secs(15) {
                last_lan = std::time::Instant::now();
                if !publish_lan_presence(&tx) {
                    break;
                }
            }
            super::state::reconcile_client_lock();
            if let Some(busy) = crate::vvyc::local_assist_session_busy() {
                if tx
                    .send(super::super::types::UiEvent::Vv(
                        VvRemoteEvent::AssistSessionBusy { busy },
                    ))
                    .is_err()
                {
                    break;
                }
            }
            if crate::vvyc::load_session().is_none() {
                session_busy = false;
                continue;
            }
            if let Some(code) = maybe_rotate_assist_code(&mut session_busy) {
                if tx
                    .send(super::super::types::UiEvent::Vv(
                        VvRemoteEvent::AssistCodeRotated { code },
                    ))
                    .is_err()
                {
                    break;
                }
            }
            if last_publish.elapsed() < Duration::from_secs(15) {
                continue;
            }
            last_publish = std::time::Instant::now();
            let session = match crate::vvyc::load_session() {
                Some(session) => session,
                None => continue,
            };
            let event = match crate::vvyc::publish_self(&session) {
                Ok(host) => VvRemoteEvent::SelfPublished {
                    device_code: host.device_code,
                    error: None,
                },
                Err(err) if err.contains("本机被控服务未运行") => VvRemoteEvent::SelfPublished {
                    device_code: String::new(),
                    error: None,
                },
                Err(err) => VvRemoteEvent::SelfPublished {
                    device_code: String::new(),
                    error: Some(err),
                },
            };
            if tx.send(super::super::types::UiEvent::Vv(event)).is_err() {
                break;
            }
            if let Ok(hosts) = crate::vvyc::list_hosts(&session) {
                if tx
                    .send(super::super::types::UiEvent::Vv(VvRemoteEvent::HostsRefreshed {
                        hosts,
                    }))
                    .is_err()
                {
                    break;
                }
            }
        }
    });
}

fn maybe_rotate_assist_code(session_busy: &mut bool) -> Option<String> {
    if !crate::vvyc::assist_access_enabled() || !crate::vvyc::assist_verify_mode().uses_temporary() {
        *session_busy = false;
        return None;
    }
    let policy = crate::vvyc::assist_refresh_policy();
    let mut due = crate::vvyc::assist_code_refresh_due();
    if policy == crate::vvyc::AssistRefreshPolicy::AfterSession {
        match crate::vvyc::local_assist_session_busy() {
            Some(true) => *session_busy = true,
            Some(false) => {
                if *session_busy {
                    due = true;
                }
                *session_busy = false;
            }
            None => {}
        }
    } else {
        *session_busy = false;
    }
    if !due {
        return None;
    }
    let code = crate::vvyc::rotate_assist_code();
    if let Some(session) = crate::vvyc::load_session() {
        let _ = crate::vvyc::publish_self(&session);
    }
    Some(code)
}

pub(crate) fn choose_assist_verify_mode(mut state: Signal<MatteUiState>, mode: crate::vvyc::AssistVerifyMode) {
    {
        let mut st = state.write();
        st.vv.assist_verify_open = false;
        if mode.uses_custom() && st.vv.custom_assist_code.is_empty() {
            st.vv.assist_verify_pending = Some(mode);
            st.vv.custom_code_editing = true;
            st.vv.custom_code_draft.clear();
            st.vv.status.clear();
            return;
        }
        crate::vvyc::set_assist_verify_mode(mode);
        st.vv.assist_verify_mode = mode;
        st.vv.assist_verify_pending = None;
        st.vv.status = format!("已切换为{}。", mode.label());
    }
    spawn_publish_self(state);
}

pub(crate) fn cancel_custom_assist_code(mut state: Signal<MatteUiState>) {
    let mut st = state.write();
    st.vv.custom_code_editing = false;
    st.vv.assist_verify_pending = None;
    st.vv.custom_code_draft.clear();
}

pub(crate) fn save_custom_assist_code(mut state: Signal<MatteUiState>) {
    let draft = state.read().vv.custom_code_draft.clone();
    let code = match crate::vvyc::save_custom_assist_code(&draft) {
        Ok(code) => code,
        Err(err) => {
            state.write().vv.status = err;
            return;
        }
    };
    {
        let mut st = state.write();
        st.vv.custom_assist_code = code;
        st.vv.custom_code_visible = false;
        st.vv.custom_code_editing = false;
        st.vv.custom_code_draft.clear();
        if let Some(mode) = st.vv.assist_verify_pending.take() {
            crate::vvyc::set_assist_verify_mode(mode);
            st.vv.assist_verify_mode = mode;
        }
        st.vv.status = "已保存自定义验证码。".into();
    }
    spawn_publish_self(state);
}

pub(crate) fn spawn_rotate_assist_code(mut state: Signal<MatteUiState>) {
    let code = crate::vvyc::rotate_assist_code();
    {
        let mut st = state.write();
        st.vv.local_assist_code = code;
        st.vv.assist_code_visible = true;
        st.vv.assist_refresh_open = false;
        st.vv.assist_refresh_sub_open = false;
        st.vv.status = "已刷新临时验证码。".into();
    }
    spawn_publish_self(state);
}

pub(crate) fn set_assist_refresh_policy(
    mut state: Signal<MatteUiState>,
    policy: crate::vvyc::AssistRefreshPolicy,
) {
    crate::vvyc::set_assist_refresh_policy(policy);
    let mut st = state.write();
    st.vv.assist_refresh_policy = policy;
    st.vv.assist_refresh_open = false;
    st.vv.assist_refresh_sub_open = false;
    st.vv.status = format!("已设为{}。", policy.caption());
}

pub(crate) fn request_assist_code(mut state: Signal<MatteUiState>) {
    let mut st = state.write();
    if st.vv.busy || st.busy || st.connecting {
        return;
    }
    let digits = st
        .vv
        .partner_id
        .chars()
        .filter(|ch| ch.is_ascii_digit())
        .count();
    if digits != 9 {
        st.vv.status = "请输入对方的 9 位设备 ID。".into();
        return;
    }
    st.vv.partner_code.clear();
    st.vv.partner_code_prompt = true;
    st.vv.status.clear();
}

pub(crate) fn cancel_assist_code(mut state: Signal<MatteUiState>) {
    let mut st = state.write();
    if st.vv.busy {
        return;
    }
    st.vv.partner_code_prompt = false;
    st.vv.partner_code.clear();
}

pub(crate) fn spawn_assist_connect(mut state: Signal<MatteUiState>) {
    let (device_code, assist_code, tx) = {
        let mut st = state.write();
        if st.vv.busy || st.busy || st.connecting {
            return;
        }
        let device_code = st.vv.partner_id.clone();
        let assist_code = st.vv.partner_code.clone();
        let digits = device_code.chars().filter(|ch| ch.is_ascii_digit()).count();
        if digits != 9 {
            st.vv.status = "请输入对方的 9 位设备 ID。".into();
            return;
        }
        if assist_code.trim().is_empty() {
            st.vv.partner_code_prompt = true;
            st.vv.status = "请输入验证码。".into();
            return;
        }
        st.vv.busy = true;
        st.vv.status = "正在通过设备 ID 连接…".into();
        (device_code, assist_code, st.tx.clone())
    };
    std::thread::spawn(move || {
        let result = crate::vvyc::load_session()
            .ok_or_else(|| "请先登录。".to_string())
            .and_then(|session| {
                let host = crate::vvyc::lookup_assist(&session, &device_code, &assist_code)?;
                let target = crate::vvyc::prepare_assist_host(&session, &host, &device_code, &assist_code)
                    .and_then(|input| find_saved_target(&host.name, &input))?;
                Ok((host, target))
            });
        let event = match result {
            Ok((host, target)) => VvRemoteEvent::ConnectPrepared {
                host_id: host.id.clone(),
                host: Some(host),
                target,
                error: None,
                intent: super::state::VvIntent::Control,
            },
            Err(err) => VvRemoteEvent::ConnectPrepared {
                host_id: String::new(),
                host: None,
                target: String::new(),
                error: Some(err),
                intent: super::state::VvIntent::Control,
            },
        };
        let _ = tx.send(UiEvent::Vv(event));
    });
}

pub(crate) fn spawn_rotate_piu_invite(mut state: Signal<MatteUiState>) {
    let (exe, tx) = {
        let mut st = state.write();
        if st.local_host_busy {
            return;
        }
        if !st.local_host.installed {
            st.vv.status = "本机接收组件未就绪，无法刷新邀请。".into();
            return;
        }
        st.local_host_busy = true;
        st.vv.status = "正在刷新 PiuLink 邀请…".into();
        (st.exe_path.clone(), st.tx.clone())
    };
    std::thread::spawn(move || {
        let stop = AtomicBool::new(false);
        let invite_on = match crate::settings::query_local_access_summary(&exe, &stop) {
            crate::settings::LocalHostPoll::Ready(summary)
            | crate::settings::LocalHostPoll::Offline(summary) => {
                summary.enabled || summary.link.is_some()
            }
            crate::settings::LocalHostPoll::TransientBusy => false,
        };
        let result = if invite_on {
            crate::settings::rotate_local_invite(&exe, &stop)
        } else {
            crate::settings::enable_local_invite(&exe, &stop)
        };
        let _ = tx.send(super::super::types::UiEvent::LocalInviteUpdated {
            result,
            notice: "已刷新 PiuLink 邀请",
        });
    });
}

pub(crate) fn spawn_enable_assist_invite(mut state: Signal<MatteUiState>) {
    let (exe, tx) = {
        let mut st = state.write();
        if st.local_host_busy {
            return;
        }
        if !st.local_host.installed {
            st.vv.status = "本机接收组件未就绪，无法生成协助链接。".into();
            return;
        }
        st.local_host_busy = true;
        st.local_host_error.clear();
        st.vv.status = "正在生成本机协助链接…".into();
        (st.exe_path.clone(), st.tx.clone())
    };
    std::thread::spawn(move || {
        let stop = AtomicBool::new(false);
        let result = crate::settings::enable_local_invite(&exe, &stop);
        let _ = tx.send(super::super::types::UiEvent::LocalInviteUpdated {
            result,
            notice: "已生成本机协助链接",
        });
    });
}

pub(crate) fn spawn_set_assist_access(mut state: Signal<MatteUiState>, enabled: bool) {
    let (exe, installed, tx) = {
        let mut st = state.write();
        if st.local_host_busy {
            return;
        }
        crate::vvyc::set_assist_access_enabled(enabled);
        st.vv.assist_access = enabled;
        st.vv.assist_code_visible = false;
        st.vv.status.clear();
        let installed = st.local_host.installed;
        if installed {
            st.local_host_busy = true;
        }
        (st.exe_path.clone(), installed, st.tx.clone())
    };
    std::thread::spawn(move || {
        let mut invite_error = None;
        if installed {
            let stop = AtomicBool::new(false);
            let result = if enabled {
                crate::settings::enable_local_invite(&exe, &stop)
            } else {
                // Shared links must stop working, while this account can still
                // reach the host through VV远程 using the rotated invite.
                crate::settings::rotate_local_invite(&exe, &stop)
            };
            if let Err(err) = &result {
                invite_error = Some(err.clone());
            }
            let _ = tx.send(super::super::types::UiEvent::LocalInviteUpdated {
                result,
                notice: "",
            });
        }
        let publish = crate::vvyc::load_session()
            .ok_or_else(|| "请先登录。".to_string())
            .and_then(|session| {
                crate::vvyc::publish_self(&session)
            });
        if let Ok(host) = &publish {
            let _ = tx.send(super::super::types::UiEvent::Vv(VvRemoteEvent::SelfPublished {
                device_code: host.device_code.clone(),
                error: None,
            }));
        }
        if let Some(err) = invite_error.or_else(|| publish.err()) {
            let _ = tx.send(super::super::types::UiEvent::Vv(VvRemoteEvent::HostNotice { status: err }));
        }
    });
}

pub(crate) fn spawn_set_lan_stealth(mut state: Signal<MatteUiState>, enabled: bool) {
    match crate::settings::set_lan_stealth(enabled) {
        Ok(()) => {
            let mut st = state.write();
            st.vv.lan_stealth = enabled;
            st.vv.status.clear();
        }
        Err(err) => state.write().vv.status = err,
    }
}

pub(crate) fn spawn_set_public_access(mut state: Signal<MatteUiState>, enabled: bool) {
    let (exe, tx) = {
        let mut st = state.write();
        if st.local_host_busy {
            return;
        }
        if !st.local_host.installed {
            st.vv.status = "本机接收组件未就绪，无法更改公网直连。".into();
            return;
        }
        st.local_host_busy = true;
        (st.exe_path.clone(), st.tx.clone())
    };
    std::thread::spawn(move || {
        let stop = AtomicBool::new(false);
        let result = crate::settings::set_local_public(&exe, enabled, None, &stop);
        let status = match &result {
            Ok(_) if enabled => "已允许公网直连。".to_string(),
            Ok(_) => "已关闭公网直连。".to_string(),
            Err(err) => err.clone(),
        };
        let _ = tx.send(super::super::types::UiEvent::LocalInviteUpdated {
            result,
            notice: if enabled {
                "已允许公网直连"
            } else {
                "已关闭公网直连"
            },
        });
        let _ = tx.send(super::super::types::UiEvent::Vv(VvRemoteEvent::HostNotice { status }));
    });
}

pub(crate) fn spawn_reveal_host_password(mut state: Signal<MatteUiState>) {
    let (exe, tx) = {
        let mut st = state.write();
        if st.local_host_busy {
            return;
        }
        if !st.local_host.installed {
            st.vv.status = "本机接收组件未就绪，无法读取连接密码。".into();
            return;
        }
        st.local_host_busy = true;
        (st.exe_path.clone(), st.tx.clone())
    };
    std::thread::spawn(move || {
        let stop = AtomicBool::new(false);
        let event = match crate::settings::reveal_local_password(&exe, &stop) {
            Ok(password) => VvRemoteEvent::PasswordRevealed {
                password: Some(password.to_string()),
                error: None,
            },
            Err(err) => VvRemoteEvent::PasswordRevealed {
                password: None,
                error: Some(err),
            },
        };
        let _ = tx.send(super::super::types::UiEvent::Vv(event));
    });
}

pub(crate) fn spawn_set_host_password(mut state: Signal<MatteUiState>) {
    spawn(async move {
        let current_fallback = state.read().vv.host_password_current.clone();
        let next_fallback = state.read().vv.host_password_new.clone();
        let current = read_dom_field("vv-host-password-current", current_fallback).await;
        let next = read_dom_field("vv-host-password-new", next_fallback)
            .await
            .trim()
            .to_string();
        let (exe, tx) = {
            let mut st = state.write();
            if st.local_host_busy {
                return;
            }
            if next.is_empty() {
                st.vv.status = "请填写新的连接密码。".into();
                return;
            }
            if !st.local_host.installed {
                st.vv.status = "本机接收组件未就绪，无法修改连接密码。".into();
                return;
            }
            st.local_host_busy = true;
            st.vv.host_password_current = current.clone();
            st.vv.host_password_new.clear();
            (st.exe_path.clone(), st.tx.clone())
        };
        std::thread::spawn(move || {
            let stop = AtomicBool::new(false);
            let current = if current.trim().is_empty() {
                None
            } else {
                Some(current.as_str())
            };
            let result = crate::settings::set_local_password(&exe, current, &next, &stop);
            let status = match &result {
                Ok(_) => "已更新本机连接密码。".to_string(),
                Err(err) => err.clone(),
            };
            let _ = tx.send(super::super::types::UiEvent::LocalInviteUpdated {
                result,
                notice: "已更新本机连接密码",
            });
            let _ = tx.send(super::super::types::UiEvent::Vv(VvRemoteEvent::HostNotice { status }));
        });
    });
}

pub(crate) fn logout(mut state: Signal<MatteUiState>) {
    crate::vvyc::logout();
    let mut st = state.write();
    st.vv.logged_in = false;
    st.vv.login_skipped = false;
    st.vv.login_gate = false;
    super::state::save_login_skipped(false);
    st.vv.password.clear();
    st.vv.cloud_hosts.clear();
    st.vv.selected_id = "local".into();
    st.vv.pane = super::state::VvPane::Device;
    st.vv.status = "已退出登录。".into();
    st.vv.local_device_code.clear();
    st.vv.partner_id.clear();
    st.vv.partner_code.clear();
    st.vv.partner_code_prompt = false;
    close_vv_title_menus(&mut st);
    st.vv.more_page = None;
    st.vv.lock_setup_open = false;
}

fn localize_vv_message(state: &MatteUiState, message: &str) -> String {
    super::super::types::localize_host_error(
        message,
        super::super::types::current_ui_locale(state),
    )
}

pub(crate) fn lock_vv_client(mut state: Signal<MatteUiState>) {
    let mut st = state.write();
    close_vv_title_menus(&mut st);
    st.vv.more_page = None;
    st.error.clear();
    st.vv.lock_error.clear();
    if !st.vv.client_lock_configured {
        st.vv.lock_setup_open = true;
        st.vv.lock_setup_then_lock = true;
        st.vv.lock_password.clear();
        st.vv.lock_password_confirm.clear();
        st.vv.status.clear();
        return;
    }
    if !st.vv.client_lock_enabled {
        if let Err(err) = super::state::set_client_lock_enabled(true) {
            st.vv.status = err;
            return;
        }
        st.vv.client_lock_enabled = true;
    }
    st.vv.lock_setup_open = false;
    st.vv.client_locked = true;
    st.vv.lock_unlocking = false;
    st.vv.lock_password_visible = false;
    st.vv.client_lock_draft.clear();
    st.vv.lock_fail_count = super::state::unlock_fail_count();
    st.vv.lock_account_offer = st.vv.lock_fail_count >= 3;
    st.vv.lock_account_mode = false;
    st.vv.lock_account_draft.clear();
    st.vv.lock_account_visible = false;
    st.vv.lock_account_busy = false;
    st.vv.status.clear();
}

fn finish_client_unlock(st: &mut MatteUiState) {
    super::state::clear_unlock_failures();
    st.vv.client_locked = false;
    st.vv.assist_lock_hold = false;
    st.vv.lock_unlocking = false;
    st.vv.lock_password_visible = false;
    st.vv.client_lock_draft.clear();
    st.vv.lock_error.clear();
    st.vv.lock_fail_count = 0;
    st.vv.lock_account_offer = false;
    st.vv.lock_account_mode = false;
    st.vv.lock_account_draft.clear();
    st.vv.lock_account_visible = false;
    st.vv.lock_account_busy = false;
    st.vv.status.clear();
}

fn retry_wait_message(remaining: u64) -> String {
    format!("请 {remaining} 秒后再试。")
}

pub(crate) fn submit_vv_lock_setup(mut state: Signal<MatteUiState>) {
    spawn(async move {
        let (password_fallback, confirm_fallback, then_lock) = {
            let st = state.read();
            (
                st.vv.lock_password.clone(),
                st.vv.lock_password_confirm.clone(),
                st.vv.lock_setup_then_lock,
            )
        };
        let password = read_dom_field("vv-lock-setup-password", password_fallback).await;
        let confirm = read_dom_field("vv-lock-setup-confirm", confirm_fallback).await;
        match super::state::enable_client_lock(&password, &confirm) {
            Ok(()) => {
                let mut st = state.write();
                st.vv.client_lock_enabled = true;
                st.vv.client_lock_configured = true;
                st.vv.lock_setup_open = false;
                st.vv.lock_setup_then_lock = false;
                st.vv.lock_expanded = true;
                st.vv.lock_password.clear();
                st.vv.lock_password_confirm.clear();
                st.vv.lock_error.clear();
                st.vv.client_locked = then_lock;
                st.vv.lock_unlocking = false;
                st.vv.lock_password_visible = false;
                st.vv.client_lock_draft.clear();
                st.vv.status.clear();
                st.error.clear();
            }
            Err(err) => state.write().vv.lock_error = err,
        }
    });
}

pub(crate) fn unlock_vv_client(mut state: Signal<MatteUiState>) {
    spawn(async move {
        let remaining = super::state::unlock_retry_remaining();
        if remaining > 0 {
            let mut st = state.write();
            st.vv.client_lock_draft.clear();
            st.vv.lock_error = retry_wait_message(remaining);
            return;
        }
        let fallback = state.read().vv.client_lock_draft.clone();
        let password = read_dom_field("vv-client-unlock", fallback).await;
        if password.is_empty() {
            state.write().vv.lock_error = "请输入锁定密码。".into();
            return;
        }
        if super::state::verify_client_lock(&password) {
            finish_client_unlock(&mut state.write());
        } else {
            let failures = super::state::record_unlock_failure();
            let wait = super::state::unlock_retry_remaining();
            let mut st = state.write();
            st.vv.client_lock_draft.clear();
            st.vv.lock_fail_count = failures;
            st.vv.lock_account_offer = failures >= 3;
            st.vv.lock_error = if failures >= 3 {
                format!("锁定密码不正确。可使用账号密码解锁，请 {wait} 秒后再试。")
            } else {
                format!("锁定密码不正确。请 {wait} 秒后再试。")
            };
        }
    });
}

pub(crate) fn unlock_vv_with_account(mut state: Signal<MatteUiState>) {
    if state.read().vv.lock_account_busy {
        return;
    }
    spawn(async move {
        if !state.read().vv.lock_account_offer {
            return;
        }
        let remaining = super::state::unlock_retry_remaining();
        if remaining > 0 {
            let mut st = state.write();
            st.vv.lock_account_draft.clear();
            st.vv.lock_error = retry_wait_message(remaining);
            return;
        }
        let (logged_in, server, email, fallback) = {
            let st = state.read();
            (
                st.vv.logged_in,
                st.vv.server.clone(),
                st.vv.email.clone(),
                st.vv.lock_account_draft.clone(),
            )
        };
        if !logged_in || email.trim().is_empty() {
            state.write().vv.lock_error = "当前未登录账号，无法使用账号密码解锁。".into();
            return;
        }
        let password = read_dom_field("vv-account-unlock", fallback).await;
        if password.is_empty() {
            state.write().vv.lock_error = "请输入账号密码。".into();
            return;
        }
        {
            let mut st = state.write();
            st.vv.lock_account_busy = true;
            st.vv.lock_error = "正在验证账号密码…".into();
        }
        let result = tokio::task::spawn_blocking(move || {
            crate::vvyc::verify_account_password(&server, &email, &password)
        })
        .await;
        match result {
            Ok(Ok(())) => finish_client_unlock(&mut state.write()),
            Ok(Err(err)) => {
                let credential_failed = err.contains("邮箱或密码不正确");
                if credential_failed {
                    let _ = super::state::record_unlock_failure();
                }
                let mut st = state.write();
                st.vv.lock_account_busy = false;
                st.vv.lock_account_draft.clear();
                st.vv.lock_error = if credential_failed {
                    "账号密码不正确。".into()
                } else {
                    err
                };
            }
            Err(_) => {
                let mut st = state.write();
                st.vv.lock_account_busy = false;
                st.vv.lock_error = "账号密码验证失败，请稍后重试。".into();
            }
        }
    });
}

pub(crate) fn spawn_vv_check_update(mut state: Signal<MatteUiState>) {
    if state.read().update_busy {
        return;
    }
    let (exe, tx) = {
        let mut st = state.write();
        st.update_busy = true;
        st.update_status = "正在检查更新…".into();
        st.vv.more_page = Some(super::state::VvMorePage::Update);
        st.vv.more_menu_open = false;
        st.vv.account_menu_open = false;
        st.vv.vdd_warn_open = false;
        (st.exe_path.clone(), st.tx.clone())
    };
    std::thread::spawn(move || {
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let result = crate::settings::check_for_update(&exe, &cancel);
        let _ = tx.send(super::super::types::UiEvent::UpdateChecked(result));
    });
}

pub(crate) fn spawn_vv_install_update(mut state: Signal<MatteUiState>) {
    if state.read().update_busy {
        return;
    }
    let prepared = state.read().prepared_update.clone();
    if let Some(prepared) = prepared {
        let tx = state.read().tx.clone();
        {
            let mut st = state.write();
            st.update_busy = true;
            st.update_status = "正在打开安装程序…".into();
        }
        std::thread::spawn(move || {
            let _ = tx.send(super::super::types::UiEvent::UpdateOpened(prepared.open_verified()));
        });
        return;
    }
    let release = state.read().update_release.clone();
    let Some(release) = release else {
        state.write().update_status = "请先检查更新。".into();
        return;
    };
    let exe = state.read().exe_path.clone();
    let tx = state.read().tx.clone();
    state.write().update_busy = true;
    state.write().update_status = "正在下载更新…".into();
    std::thread::spawn(move || {
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let result = crate::settings::prepare_update(&exe, &release, &cancel).map(|prepared| {
            let message = format!(
                "更新包已就绪（{:.1} MB），可以开始安装。",
                prepared.path.metadata().map(|meta| meta.len()).unwrap_or(prepared.downloaded) as f64 / 1_048_576.0
            );
            (message, prepared)
        });
        let _ = tx.send(super::super::types::UiEvent::UpdatePrepared(result));
    });
}

pub(crate) fn handle_event(mut state: Signal<MatteUiState>, event: VvRemoteEvent) {
    match event {
        VvRemoteEvent::AccountFinished {
            status,
            email,
            logged_in,
            hosts,
            error,
            reload_devices,
        } => {
            {
                let mut s = state.write();
                s.vv.busy = false;
                s.vv.logged_in = logged_in;
                if !email.is_empty() {
                    s.vv.email = email;
                }
                if logged_in {
                    s.vv.password.clear();
                    s.vv.login_gate = false;
                    s.vv.login_skipped = true;
                    super::state::save_login_skipped(true);
                }
                if !hosts.is_empty() || logged_in {
                    let local_id = crate::vvyc::local_registered_host_id();
                    let kept_live = s
                        .vv
                        .cloud_hosts
                        .iter()
                        .filter(|host| host_has_live_stream(&s, &host.id))
                        .cloned()
                        .collect::<Vec<_>>();
                    s.vv.cloud_hosts = hosts
                        .into_iter()
                        .filter(|host| local_id.as_deref() != Some(host.id.as_str()))
                        .collect();
                    for host in kept_live {
                        if local_id.as_deref() != Some(host.id.as_str())
                            && !s.vv.cloud_hosts.iter().any(|item| item.id == host.id)
                        {
                            s.vv.cloud_hosts.push(host);
                        }
                    }
                    s.vv.sync_selection();
                }
                s.vv.status = status.clone();
                if let Some(err) = error {
                    s.error = err;
                }
            }
            announce(state, status);
            if reload_devices {
                spawn_load_devices(state);
            }
            if logged_in {
                ensure_presence_loop(state);
                spawn_publish_self(state);
            }
        }
        VvRemoteEvent::ConnectPrepared {
            host_id,
            host,
            target,
            error,
            intent,
        } => {
            {
                let mut st = state.write();
                st.vv.busy = false;
                if error.is_none() && !target.is_empty() {
                    st.vv.partner_code_prompt = false;
                    st.vv.partner_code.clear();
                    st.vv.remember_host_target(&host_id, &target);
                    if let Some(host) = host {
                        let local_id = crate::vvyc::local_registered_host_id();
                        if local_id.as_deref() != Some(host.id.as_str()) {
                            if let Some(existing) =
                                st.vv.cloud_hosts.iter_mut().find(|item| item.id == host.id)
                            {
                                *existing = host;
                            } else {
                                st.vv.cloud_hosts.push(host);
                            }
                        }
                    }
                    if !host_id.is_empty()
                        && matches!(
                            intent,
                            super::state::VvIntent::Control | super::state::VvIntent::View
                        )
                    {
                        st.vv.select_device(host_id.clone());
                    }
                }
            }
            if let Some(err) = error {
                state.write().vv.status = err.clone();
                announce(state, err);
            } else if !target.is_empty() {
                spawn_load_devices(state);
                match intent {
                    super::state::VvIntent::Control => {
                        start_stream(state, target, "Desktop".to_string(), None, None);
                    }
                    super::state::VvIntent::View => {
                        start_stream_view(state, target, "Desktop".to_string(), None, None);
                    }
                    super::state::VvIntent::Files => {
                        let mut st = state.write();
                        st.selected_id = target;
                        st.sync_draft_from_selected();
                        st.navigate_to_modal(super::super::types::ModalKind::Transfer);
                        st.vv.status = "已打开文件传输。".into();
                    }
                    super::state::VvIntent::Terminal => {
                        let host = crate::devices::Endpoint::parse_persisted(&target)
                            .map(|endpoint| endpoint.host)
                            .unwrap_or_default();
                        let mut st = state.write();
                        st.selected_id = target.clone();
                        if st.open_ssh_device(&target) {
                            st.ssh_host = host;
                            st.ssh_port = "22".into();
                            st.ssh_user = std::env::var("USERNAME").unwrap_or_default();
                        }
                        st.vv.status = "已打开终端。".into();
                    }
                }
            }
        }
        VvRemoteEvent::AutostartFinished { auto_start, error } => {
            let mut st = state.write();
            st.local_host_busy = false;
            st.local_host.auto_start = auto_start;
            if let Some(err) = error {
                st.vv.status = err.clone();
                st.error = err;
            } else {
                st.vv.status = "已更新开机自启设置。".into();
            }
        }
        VvRemoteEvent::PiuSaved {
            device,
            error,
            connect,
        } => {
            let mut target = String::new();
            {
                let mut st = state.write();
                st.busy = false;
                st.vv.busy = false;
                st.active_cancel = None;
                st.connection_text.clear();
                if let Some(err) = error {
                    st.vv.status = err.clone();
                    st.error = err;
                } else if let Some(device) = device {
                    target = device.target().to_owned();
                    if let Some(entry) = st.devices.iter_mut().find(|item| item.id == device.id) {
                        *entry = device;
                    } else {
                        st.devices.push(device);
                    }
                    st.selected_id = target.clone();
                    st.sync_draft_from_selected();
                    st.vv.select_device(super::state::piu_device_id(&target));
                    st.vv.assist_input.clear();
                    st.vv.status = "设备已保存。".into();
                    st.error.clear();
                }
            }
            if connect && !target.is_empty() {
                start_stream(state, target, "Desktop".to_string(), None, None);
            } else {
                spawn_load_devices(state);
            }
        }
        VvRemoteEvent::HostNotice { status } => {
            let localized = localize_vv_message(&state.read(), &status);
            state.write().vv.status = localized;
        }
        VvRemoteEvent::PasswordRevealed { password, error } => {
            let mut st = state.write();
            st.local_host_busy = false;
            if let Some(err) = error {
                let localized = localize_vv_message(&st, &err);
                st.vv.status = localized;
                st.error.clear();
            } else if let Some(password) = password {
                st.vv.revealed_password = password;
                st.vv.status = "已显示本机连接密码。".into();
            }
        }
        VvRemoteEvent::AssistSessionBusy { busy } => {
            let mut st = state.write();
            if busy {
                if st.vv.client_lock_enabled && st.vv.lock_on_assist && !st.vv.client_locked {
                    st.vv.client_locked = true;
                    st.vv.assist_lock_hold = true;
                    st.vv.lock_unlocking = false;
                    st.vv.client_lock_draft.clear();
                    st.vv.lock_fail_count = super::state::unlock_fail_count();
                    st.vv.lock_account_offer = st.vv.lock_fail_count >= 3;
                    st.vv.lock_account_mode = false;
                    st.vv.lock_account_draft.clear();
                }
            } else if st.vv.assist_lock_hold {
                finish_client_unlock(&mut st);
            }
        }
        VvRemoteEvent::PiuQrImported { address, status } => {
            let mut st = state.write();
            st.qr_import_busy = false;
            if let Some(address) = address {
                st.vv.assist_input = address;
            }
            if !status.is_empty() {
                st.vv.status = status;
            } else if st.vv.status == "正在选择图片…" {
                st.vv.status.clear();
            }
        }
        VvRemoteEvent::WindowMinimized => {
            let mut st = state.write();
            if st.vv.client_lock_enabled && st.vv.lock_on_minimize && !st.vv.client_locked {
                st.vv.client_locked = true;
                st.vv.lock_unlocking = false;
                st.vv.client_lock_draft.clear();
                st.vv.lock_fail_count = super::state::unlock_fail_count();
                st.vv.lock_account_offer = st.vv.lock_fail_count >= 3;
                st.vv.lock_account_mode = false;
                st.vv.lock_account_draft.clear();
            }
        }
        VvRemoteEvent::AssistCodeRotated { code } => {
            let mut st = state.write();
            st.vv.local_assist_code = code;
            st.vv.assist_code_visible = false;
        }
        VvRemoteEvent::HostsRefreshed { hosts } => {
            let mut s = state.write();
            let local_id = crate::vvyc::local_registered_host_id();
            let kept_live = s
                .vv
                .cloud_hosts
                .iter()
                .filter(|host| host_has_live_stream(&s, &host.id))
                .cloned()
                .collect::<Vec<_>>();
            s.vv.cloud_hosts = hosts
                .into_iter()
                .filter(|host| local_id.as_deref() != Some(host.id.as_str()))
                .collect();
            for host in kept_live {
                if local_id.as_deref() != Some(host.id.as_str())
                    && !s.vv.cloud_hosts.iter().any(|item| item.id == host.id)
                {
                    s.vv.cloud_hosts.push(host);
                }
            }
            s.vv.sync_selection();
        }
        VvRemoteEvent::SelfPublished { device_code, error } => {
            let mut st = state.write();
            if let Some(err) = error {
                if st.vv.local_device_code.is_empty() {
                    st.vv.status = err;
                }
            } else if !device_code.is_empty() {
                st.vv.local_device_code = device_code;
                if st.error.contains("无法连接账号服务器") || st.error.contains("主机已绑定") {
                    st.error.clear();
                }
                if st.vv.status.contains("无法连接账号服务器") || st.vv.status.contains("主机已绑定") {
                    st.vv.status.clear();
                }
            }
        }
        VvRemoteEvent::PiuDiscovered { devices, reachable, error } => {
            let mut st = state.write();
            st.busy = false;
            st.vv.busy = false;
            st.active_cancel = None;
            if let Some(err) = error {
                st.vv.status = err.clone();
                st.error = err;
            } else {
                let count = devices.len();
                st.discovered = devices;
                st.vv.lan_reachable = reachable;
                st.vv.lan_checked = true;
                st.vv.status = format!("已找到 {count} 台局域网设备。");
                st.error.clear();
            }
        }
        VvRemoteEvent::LanPresence { discovered, reachable } => {
            let mut st = state.write();
            if st.vv.busy || st.busy {
                return;
            }
            st.discovered = discovered;
            st.vv.lan_reachable = reachable;
            st.vv.lan_checked = true;
        }
    }
}

pub(crate) fn spawn_refresh_network(mut state: Signal<MatteUiState>) {
    let (exe, tx) = {
        let mut st = state.write();
        if st.local_host_busy {
            return;
        }
        st.local_host_busy = true;
        (st.exe_path.clone(), st.tx.clone())
    };
    std::thread::spawn(move || {
        let stop = AtomicBool::new(false);
        let result = crate::settings::run_local_host_action(&exe, "refreshStatus", None, &stop);
        let notice = if result.is_ok() {
            "已刷新本机网络状态"
        } else {
            "刷新本机网络状态失败"
        };
        let status = match &result {
            Ok(_) => "已刷新本机网络状态。".to_string(),
            Err(err) => err.clone(),
        };
        let _ = tx.send(UiEvent::LocalHostSettingsUpdated {
            kind: super::super::types::HostUpdateKind::General,
            result,
            notice,
            clear_passwords: false,
        });
        let _ = tx.send(UiEvent::Vv(VvRemoteEvent::HostNotice { status }));
    });
}

pub(crate) fn spawn_save_host_port(mut state: Signal<MatteUiState>, port: Option<u16>) {
    let (exe, tx) = {
        let mut st = state.write();
        if st.local_host_busy {
            return;
        }
        if !st.local_host.ready {
            st.vv.status = "本机接收组件未就绪，无法更改被控端口。".into();
            st.host_port_error = st.vv.status.clone();
            return;
        }
        st.local_host_busy = true;
        st.host_port_error.clear();
        (st.exe_path.clone(), st.tx.clone())
    };
    std::thread::spawn(move || {
        let stop = AtomicBool::new(false);
        let result = crate::settings::set_local_host_port(&exe, port, None, &stop);
        let status = match &result {
            Ok(_) if port.is_some() => "被控端口已保存，正在重启串流服务。".to_string(),
            Ok(_) => "已恢复默认被控端口，正在重启串流服务。".to_string(),
            Err(err) => err.clone(),
        };
        let _ = tx.send(UiEvent::LocalHostSettingsUpdated {
            kind: super::super::types::HostUpdateKind::Port,
            result,
            notice: if port.is_some() {
                "被控端口已保存，正在重启串流服务"
            } else {
                "已恢复默认被控端口，正在重启串流服务"
            },
            clear_passwords: false,
        });
        let _ = tx.send(UiEvent::Vv(VvRemoteEvent::HostNotice { status }));
    });
}

pub(crate) fn spawn_add_client_port(mut state: Signal<MatteUiState>, port: u16) {
    match crate::devices::add_extra_connect_port(port) {
        Ok(()) => {
            let mut st = state.write();
            st.extra_connect_ports = crate::devices::extra_connect_ports();
            st.custom_port_input.clear();
            st.custom_port_error.clear();
            st.vv.status = format!("已把端口 {port} 加入连接与扫描列表。");
        }
        Err(err) => {
            let mut st = state.write();
            st.custom_port_error = err.clone();
            st.vv.status = err;
        }
    }
}

pub(crate) fn spawn_remove_client_port(mut state: Signal<MatteUiState>, port: u16) {
    match crate::devices::remove_extra_connect_port(port) {
        Ok(()) => {
            let mut st = state.write();
            st.extra_connect_ports = crate::devices::extra_connect_ports();
            st.custom_port_error.clear();
            st.vv.status = format!("已从连接与扫描列表移除端口 {port}。");
        }
        Err(err) => {
            let mut st = state.write();
            st.custom_port_error = err.clone();
            st.vv.status = err;
        }
    }
}

pub(crate) fn spawn_save_rendezvous(mut state: Signal<MatteUiState>, raw: String, reset: bool) {
    let parsed = if reset {
        Ok(piulink_host_core::access_authority::default_rendezvous_servers())
    } else {
        parse_rendezvous_servers(&raw)
    };
    let parsed = match parsed {
        Ok(list) => list,
        Err(err) => {
            let mut st = state.write();
            st.rendezvous_servers_feedback.clear();
            st.rendezvous_servers_error = err.clone();
            st.vv.status = err;
            return;
        }
    };
    match crate::devices::save_rendezvous_servers(&parsed) {
        Ok(saved) => {
            let (exe, tx, installed) = {
                let mut st = state.write();
                st.rendezvous_servers_input = saved.join("\n");
                st.rendezvous_servers_error.clear();
                st.rendezvous_servers_feedback = if reset {
                    format!("已恢复默认打洞服务器，共 {} 个。", saved.len())
                } else {
                    format!("已保存 {} 个打洞服务器。", saved.len())
                };
                st.vv.status = st.rendezvous_servers_feedback.clone();
                (
                    st.exe_path.clone(),
                    st.tx.clone(),
                    st.local_host.installed,
                )
            };
            if installed {
                std::thread::spawn(move || {
                    let stop = AtomicBool::new(false);
                    let result = crate::settings::set_local_rendezvous_servers(&exe, saved, &stop);
                    let _ = tx.send(UiEvent::LocalHostSettingsUpdated {
                        kind: super::super::types::HostUpdateKind::General,
                        result,
                        notice: "打洞服务器列表已同步到本机被控服务",
                        clear_passwords: false,
                    });
                });
            }
        }
        Err(err) => {
            let mut st = state.write();
            st.rendezvous_servers_feedback.clear();
            st.rendezvous_servers_error = err.clone();
            st.vv.status = err;
        }
    }
}

pub(crate) fn spawn_save_engine_network(
    mut state: Signal<MatteUiState>,
    upnp: Option<bool>,
    fec_raw: String,
    ping_raw: String,
) {
    let Ok(fec) = fec_raw.trim().parse::<u32>() else {
        let mut st = state.write();
        st.host_engine_error = "FEC 冗余比例须为 1 到 255 之间的整数。".into();
        st.vv.status = st.host_engine_error.clone();
        return;
    };
    if !(1..=255).contains(&fec) {
        let mut st = state.write();
        st.host_engine_error = "FEC 冗余比例须在 1 到 255 之间。".into();
        st.vv.status = st.host_engine_error.clone();
        return;
    }
    let Ok(ping) = ping_raw.trim().parse::<i32>() else {
        let mut st = state.write();
        st.host_engine_error = "心跳超时须为 -1（默认 20 秒）或正整数毫秒。".into();
        st.vv.status = st.host_engine_error.clone();
        return;
    };
    if ping < -1 || ping == 0 {
        let mut st = state.write();
        st.host_engine_error = "心跳超时须为 -1（默认 20 秒）或正整数毫秒，不可为 0。".into();
        st.vv.status = st.host_engine_error.clone();
        return;
    }
    let cfg = {
        let mut st = state.write();
        if let Some(upnp) = upnp {
            st.host_engine_cfg.upnp = upnp;
        }
        st.host_engine_cfg.fec_percentage = fec;
        st.host_engine_cfg.ping_timeout = ping;
        st.host_engine_fec_input = fec.to_string();
        st.host_engine_ping_input = ping.to_string();
        st.host_engine_error.clear();
        st.host_engine_cfg.clone()
    };
    match crate::settings::save_host_engine_config(&cfg) {
        Ok(()) => state.write().vv.status = "已保存传输调优。".into(),
        Err(err) => {
            let mut st = state.write();
            st.host_engine_error = err.clone();
            st.vv.status = err;
        }
    }
}

fn parse_rendezvous_servers(raw: &str) -> Result<Vec<String>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("official")
        || trimmed.eq_ignore_ascii_case("default")
    {
        return Ok(piulink_host_core::access_authority::default_rendezvous_servers());
    }
    let mut valid = Vec::new();
    for part in raw.split(['\n', '\r', ',', ';']) {
        if let Some(normalized) =
            piulink_host_core::access_authority::normalize_rendezvous_server(part)
        {
            if !valid.contains(&normalized) {
                valid.push(normalized);
            }
        }
    }
    if valid.is_empty() {
        Err("未识别到有效的打洞服务器地址，请每行输入一个以 https:// 开头的地址。".into())
    } else {
        Ok(valid)
    }
}

pub(crate) fn valid_host_port(port: u16) -> bool {
    if !(crate::devices::MIN_CUSTOM_PORT..=crate::devices::MAX_CUSTOM_PORT).contains(&port) {
        return false;
    }
    let p = i32::from(port);
    let derived = [p, p - 5, p + 1, p + 9, p + 10, p + 11, p + 21];
    !derived
        .iter()
        .any(|&d| (48011..=48013).contains(&d) || (58011..=58013).contains(&d))
}

pub(crate) fn lan_device_online(
    checked: bool,
    reachable: &[String],
    discovered: &[crate::commands::Device],
    address: &str,
    target: &str,
) -> bool {
    let matches = |candidate: &str| {
        device_address_matches(address, candidate) || device_address_matches(target, candidate)
    };
    if checked {
        reachable.iter().any(|item| matches(item))
    } else {
        discovered
            .iter()
            .any(|item| item.target() == target || matches(&item.address))
    }
}

fn publish_lan_presence(tx: &tokio::sync::mpsc::UnboundedSender<UiEvent>) -> bool {
    let cancel = AtomicBool::new(false);
    let Ok((discovered, reachable)) = scan_lan_presence(&cancel) else {
        return true;
    };
    tx.send(UiEvent::Vv(VvRemoteEvent::LanPresence {
        discovered,
        reachable,
    }))
    .is_ok()
}

fn scan_lan_presence(
    cancel: &AtomicBool,
) -> Result<(Vec<crate::commands::Device>, Vec<String>), String> {
    let discovered = match Backend::call(Action::Discover, cancel, |_, _| {}) {
        Ok(Reply::Discovered(devices)) => devices,
        Ok(Reply::Cancelled) => return Err("操作已取消。".into()),
        Ok(_) => return Err("局域网搜索失败。".into()),
        Err(err) => return Err(err),
    };
    let saved = match Backend::call(Action::LoadDevices, cancel, |_, _| {}) {
        Ok(Reply::Devices(devices)) => devices,
        _ => Vec::new(),
    };
    let mut reachable = discovered
        .iter()
        .map(|device| device.address.clone())
        .collect::<Vec<_>>();
    let missing = saved
        .iter()
        .filter(|device| {
            !discovered.iter().any(|item| {
                item.target() == device.target()
                    || device_address_matches(&device.address, &item.address)
            })
        })
        .map(|device| {
            if device.address.trim().is_empty() {
                device.target().to_string()
            } else {
                device.address.clone()
            }
        })
        .collect::<Vec<_>>();
    reachable.extend(probe_lan_addresses(missing));
    for device in &saved {
        if reachable.iter().any(|item| {
            device_address_matches(&device.address, item) || device_address_matches(device.target(), item)
        }) && !reachable.iter().any(|item| item == &device.address)
        {
            reachable.push(device.address.clone());
        }
    }
    Ok((discovered, reachable))
}

fn probe_lan_addresses(addresses: Vec<String>) -> Vec<String> {
    if addresses.is_empty() {
        return Vec::new();
    }
    let next = AtomicUsize::new(0);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        for _ in 0..addresses.len().min(16) {
            let next = &next;
            let addresses = &addresses;
            let tx = tx.clone();
            scope.spawn(move || {
                while let Some(address) = addresses.get(next.fetch_add(1, Ordering::Relaxed)) {
                    if crate::native_session::probe_port(address, Duration::from_millis(700)).is_ok() {
                        let _ = tx.send(address.clone());
                    }
                }
            });
        }
    });
    drop(tx);
    rx.into_iter().collect()
}

pub(crate) fn device_address_matches(device_address: &str, needle: &str) -> bool {
    let device_address = device_address.trim();
    let needle = needle.trim();
    if device_address.is_empty() || needle.is_empty() {
        return false;
    }
    if device_address.eq_ignore_ascii_case(needle) {
        return true;
    }
    device_address
        .strip_prefix(needle)
        .is_some_and(|rest| rest.starts_with(':'))
        || needle
            .strip_prefix(device_address)
            .is_some_and(|rest| rest.starts_with(':'))
}

fn find_saved_target(name: &str, input: &str) -> Result<String, String> {
    let cancel = AtomicBool::new(false);
    let devices = Backend::call(Action::LoadDevices, &cancel, |_, _| {})?;
    let Reply::Devices(devices) = devices else {
        return Err("无法读取已保存的设备。".into());
    };
    devices
        .iter()
        .find(|device| device_address_matches(&device.address, input))
        .or_else(|| devices.iter().find(|device| device.name == name))
        .map(|device| device.target().to_string())
        .ok_or_else(|| "设备已准备，但还没有出现在本机列表中。".to_string())
}

#[cfg(test)]
mod address_tests {
    use super::device_address_matches;

    #[test]
    fn address_match_requires_the_same_host() {
        assert!(device_address_matches("192.168.1.10:58989", "192.168.1.10"));
        assert!(device_address_matches("192.168.1.10", "192.168.1.10:58989"));
        assert!(!device_address_matches("110.0.0.1", "10.0.0.1"));
        assert!(!device_address_matches("", "10.0.0.1"));
    }

    #[test]
    fn checked_lan_device_stays_offline_when_probe_misses_it() {
        let discovered = Vec::new();
        assert!(!super::lan_device_online(
            true,
            &[],
            &discovered,
            "10.0.0.6",
            "10.0.0.6",
        ));
        assert!(super::lan_device_online(
            true,
            &["10.0.0.6:58989".into()],
            &discovered,
            "10.0.0.6",
            "10.0.0.6",
        ));
    }
}

fn host_has_live_stream(state: &MatteUiState, host_id: &str) -> bool {
    let Some(target) = state.vv.host_targets.get(host_id) else {
        return false;
    };
    state.live_streams.iter().any(|entry| {
        entry.dest.target == *target && entry.running.load(Ordering::Acquire)
    })
}

pub(crate) fn vv_id_stream_target(st: &MatteUiState, id: &str) -> Option<String> {
    if id == "local" {
        return None;
    }
    if let Some(target) = super::state::piu_target(id) {
        return Some(target.to_string());
    }
    if let Some(mapped) = st.vv.host_targets.get(id) {
        return Some(mapped.clone());
    }
    let host = st.vv.cloud_hosts.iter().find(|host| host.id == id)?;
    for addr in &host.lan_addresses {
        let needle = addr.trim();
        if needle.is_empty() {
            continue;
        }
        if let Some(device) = st
            .devices
            .iter()
            .find(|device| device_address_matches(&device.address, needle))
        {
            return Some(device.target().to_string());
        }
    }
    if let Some(device) = st.devices.iter().find(|device| device.name == host.name) {
        return Some(device.target().to_string());
    }
    st.live_streams.iter().find_map(|entry| {
        st.devices.iter().find(|device| {
            device.target() == entry.dest.target && device.name == host.name
        })?;
        Some(entry.dest.target.clone())
    })
}

pub(crate) fn disconnect_vv_target(mut state: Signal<MatteUiState>, target: String) {
    let stopped = {
        let mut st = state.write();
        if st.stop_stream_for_target(&target) {
            st.vv.status = "正在断开远控…".into();
            true
        } else {
            false
        }
    };
    if stopped {
        announce(state, "正在断开远控");
    }
}

pub(crate) fn disconnect_all_vv_streams(mut state: Signal<MatteUiState>) {
    let stopped = {
        let mut st = state.write();
        let mut any = false;
        for entry in &st.live_streams {
            if entry.running.load(Ordering::Acquire) {
                entry.cancel.store(true, Ordering::Release);
                any = true;
            }
        }
        if any {
            st.vv.status = "正在断开所有远控…".into();
        }
        any
    };
    if stopped {
        announce(state, "正在断开所有远控");
    }
}

pub(crate) fn show_vv_remote_window(mut state: Signal<MatteUiState>, target: String) {
    let pid = state
        .read()
        .live_stream_for_target(&target)
        .map(|entry| entry.reconfigure.player_pid())
        .unwrap_or(0);
    if focus_player_window(pid) {
        state.write().vv.status = "已切换到远控窗口。".into();
        announce(state, "已切换到远控窗口");
    } else {
        state.write().vv.status = "没有找到远控窗口，请从任务栏打开。".into();
        announce(state, "没有找到远控窗口，请从任务栏打开。");
    }
}

fn focus_player_window(pid: u32) -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{HWND, LPARAM};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            EnumWindows, GetWindow, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
            SetForegroundWindow, ShowWindow, GW_OWNER, SW_RESTORE, SW_SHOW,
        };
        if pid == 0 {
            return false;
        }
        struct Find {
            pid: u32,
            hwnd: HWND,
        }
        unsafe extern "system" fn visit(hwnd: HWND, lparam: LPARAM) -> i32 {
            let find = unsafe { &mut *(lparam as *mut Find) };
            let mut owner = 0u32;
            unsafe {
                GetWindowThreadProcessId(hwnd, &mut owner);
            }
            if owner != find.pid {
                return 1;
            }
            let visible = unsafe { IsWindowVisible(hwnd) != 0 };
            let iconic = unsafe { IsIconic(hwnd) != 0 };
            if !visible && !iconic {
                return 1;
            }
            let parent = unsafe { GetWindow(hwnd, GW_OWNER) };
            if parent.is_null() {
                find.hwnd = hwnd;
                return 0;
            }
            if find.hwnd.is_null() {
                find.hwnd = hwnd;
            }
            1
        }
        let mut find = Find {
            pid,
            hwnd: std::ptr::null_mut(),
        };
        unsafe {
            EnumWindows(Some(visit), &mut find as *mut Find as LPARAM);
        }
        if find.hwnd.is_null() {
            return false;
        }
        unsafe {
            if IsIconic(find.hwnd) != 0 {
                ShowWindow(find.hwnd, SW_RESTORE);
            } else {
                ShowWindow(find.hwnd, SW_SHOW);
            }
            SetForegroundWindow(find.hwnd);
        }
        true
    }
    #[cfg(not(windows))]
    {
        let _ = pid;
        false
    }
}
