use dioxus::desktop::tao::platform::windows::WindowExtWindows;
use dioxus::desktop::tao::window::ResizeDirection;
use dioxus::desktop::window;
use dioxus::prelude::*;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::ShowWindow;

use crate::matte_icons::{Icon, IconKind, VvRemoteMark};
use crate::settings::{self};

use super::actions::*;
use super::app::{start_window_resize, use_client_runtime};
use super::modals_connection::*;
use super::modals_routes_auth::*;
use super::modals_session::*;
use super::state::*;
use super::types::*;
use super::vv_remote::{VvOverlay, VvRemoteHome, VvTitleActions, VV_REMOTE_CSS};

fn vvyc_css() -> String {
    format!(
        "{}\n{}",
        FULL_MATTE_CSS.replace("#piulink-demo", "#vvyc-app"),
        VV_REMOTE_CSS.replace("#piulink-demo", "#vvyc-app"),
    )
}

#[component]
pub(super) fn VvApp() -> Element {
    let mut state = use_client_runtime();
    let css = use_hook(vvyc_css);

    let s = state.read();
    let client_locked = s.vv.client_locked;
    let data_piu_theme = match s.matte_theme {
        settings::MatteTheme::Light => "light",
        settings::MatteTheme::Dark => "dark",
        settings::MatteTheme::System => {
            if settings::system_prefers_dark() {
                "dark"
            } else {
                "light"
            }
        }
    };
    let in_files_view = s.modal == ModalKind::Transfer;
    let vv_modal = matches!(
        s.modal,
        ModalKind::Ssh | ModalKind::AuthPrompt | ModalKind::HostPassword | ModalKind::UnlockCredential
    );
    let win_classes = format!(
        "p-windows{}",
        if s.connecting { " p-connecting" } else { "" },
    );
    let toast = s.toast.clone();
    let toast_visible = s.toast_visible;
    let toast_serial = s.toast_serial;
    let approval_pending = s.local_host.approval_id.is_some();
    drop(s);

    rsx! {
        style { "{css}" }
        div {
            id: "vvyc-app",
            class: if client_locked { "is-vv-mode is-client-locked" } else { "is-vv-mode" },
            "data-piu-theme": "{data_piu_theme}",
            tabindex: "-1",
            onclick: move |_| {
                if state.read().vv.account_menu_open
                    || state.read().vv.more_menu_open
                    || state.read().vv.vdd_warn_open
                {
                    let mut st = state.write();
                    st.vv.account_menu_open = false;
                    st.vv.more_menu_open = false;
                    st.vv.vdd_warn_open = false;
                }
            },
            onkeydown: move |e| {
                if e.key() == Key::Escape {
                    let has_modal = state.read().modal != ModalKind::None;
                    let has_menu = state.read().vv.account_menu_open
                        || state.read().vv.more_menu_open
                        || state.read().vv.vdd_warn_open
                        || state.read().vv.more_page.is_some()
                        || state.read().vv.lock_setup_open;
                    if has_menu {
                        let mut st = state.write();
                        st.vv.account_menu_open = false;
                        st.vv.more_menu_open = false;
                        st.vv.vdd_warn_open = false;
                        st.vv.more_page = None;
                        st.vv.lock_setup_open = false;
                    } else if has_modal {
                        let current_modal = state.read().modal.clone();
                        if current_modal == ModalKind::AuthPrompt {
                            send_prompt_decision(state, "cancel", None);
                            return;
                        }
                        {
                            let mut st = state.write();
                            if matches!(
                                st.modal,
                                ModalKind::HostPassword | ModalKind::UnlockCredential
                            ) {
                                clear_host_passwords(&mut st);
                            }
                            st.navigate_back_home();
                        }
                    }
                }
            },
            div { id: "p-stage",
                section { id: "p-window", class: "{win_classes}", "aria-label": "VV远程",
                    header {
                        id: "p-titlebar",
                        class: "v6-top",
                        onmousedown: move |_| {
                            window().drag();
                        },
                        ondoubleclick: move |_| {
                            let win = window();
                            win.set_maximized(!win.is_maximized());
                        },
                        div { class: "v6-topinner",
                            div { class: "p-brand-wrap",
                                button {
                                    r#type: "button",
                                    class: "v6-brand-btn",
                                    "aria-label": "VV远程",
                                    onmousedown: move |e| e.stop_propagation(),
                                    ondoubleclick: move |e| e.stop_propagation(),
                                    span { class: "v6-brand-mark",
                                        VvRemoteMark { size: 17 }
                                    }
                                    span { "VV远程" }
                                }
                                if approval_pending {
                                    span { class: "p-badge p-badge-warn", "有待批准的本机连接" }
                                }
                            }
                        }
                        VvTitleActions { state }
                        div {
                            class: "v6-win-controls",
                            onmousedown: move |e| e.stop_propagation(),
                            ondoubleclick: move |e| e.stop_propagation(),
                            onclick: move |e| e.stop_propagation(),
                            button {
                                r#type: "button",
                                class: "p-icon-button",
                                "aria-label": "最小化",
                                onclick: move |_| {
                                    window().set_minimized(true);
                                },
                                Icon { kind: IconKind::Minus, size: 15 }
                            }
                            button {
                                r#type: "button",
                                class: "p-icon-button",
                                "aria-label": "最大化或还原",
                                onclick: move |_| {
                                    let win = window();
                                    win.set_maximized(!win.is_maximized());
                                },
                                Icon { kind: IconKind::Square, size: 13 }
                            }
                            button {
                                r#type: "button",
                                class: "p-icon-button is-close",
                                "aria-label": "关闭",
                                onclick: move |_| {
                                    let hide_to_tray = std::env::var_os("PIULINK_MATTE_SMOKE").is_none()
                                        && !crate::tray::exit_requested()
                                        && settings::load_general_prefs().close_to_tray;
                                    if hide_to_tray {
                                        unsafe {
                                            ShowWindow(
                                                window().window.hwnd() as HWND,
                                                windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE,
                                            );
                                        }
                                    } else {
                                        state.write().cancel_active_work();
                                        state.write().stop_receiver();
                                        state.write().disconnect_ssh();
                                        crate::matte_ui::persist_client_lock_on_exit();
                                        window().close();
                                    }
                                },
                                Icon { kind: IconKind::X, size: 15 }
                            }
                        }
                    }

                    main {
                        id: "p-home",
                        if in_files_view {
                            div { class: "vv-subpage",
                                button {
                                    r#type: "button",
                                    class: "vv-back",
                                    onclick: move |_| {
                                        state.write().navigate_back_home();
                                    },
                                    "返回设备"
                                }
                                FileTransferPage { state }
                            }
                        } else {
                            VvRemoteHome { state }
                        }
                    }

                    if vv_modal {
                        ModalOverlay { state }
                    }

                    VvOverlay { state }

                    if approval_pending {
                        HostApprovalModal { state }
                    }

                    div {
                        key: "toast-{toast_serial}",
                        id: "p-toast",
                        class: if toast_visible { "is-visible pl-toast" } else { "" },
                        role: "status",
                        "aria-live": "polite",
                        hidden: !toast_visible,
                        "{toast}"
                    }

                    div {
                        class: "p-resize-edge p-resize-n",
                        "aria-hidden": "true",
                        onmousedown: move |e| start_window_resize(e, ResizeDirection::North),
                    }
                    div {
                        class: "p-resize-edge p-resize-s",
                        "aria-hidden": "true",
                        onmousedown: move |e| start_window_resize(e, ResizeDirection::South),
                    }
                    div {
                        class: "p-resize-edge p-resize-w",
                        "aria-hidden": "true",
                        onmousedown: move |e| start_window_resize(e, ResizeDirection::West),
                    }
                    div {
                        class: "p-resize-edge p-resize-e",
                        "aria-hidden": "true",
                        onmousedown: move |e| start_window_resize(e, ResizeDirection::East),
                    }
                    div {
                        class: "p-resize-edge p-resize-nw",
                        "aria-hidden": "true",
                        onmousedown: move |e| start_window_resize(e, ResizeDirection::NorthWest),
                    }
                    div {
                        class: "p-resize-edge p-resize-ne",
                        "aria-hidden": "true",
                        onmousedown: move |e| start_window_resize(e, ResizeDirection::NorthEast),
                    }
                    div {
                        class: "p-resize-edge p-resize-sw",
                        "aria-hidden": "true",
                        onmousedown: move |e| start_window_resize(e, ResizeDirection::SouthWest),
                    }
                    div {
                        class: "p-resize-edge p-resize-se",
                        "aria-hidden": "true",
                        onmousedown: move |e| start_window_resize(e, ResizeDirection::SouthEast),
                    }
                }
            }
        }
    }
}
