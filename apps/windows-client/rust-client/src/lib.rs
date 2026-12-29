#![cfg(windows)]

mod ai_assist;
mod auth_dialog;
mod cli;
mod clipboard;
mod commands;
mod devices;
mod feature;
mod invite;
#[path = "../../../../crates/piulink-client-app/src/key_mapping.rs"]
pub(crate) mod key_mapping;
mod matte_icons;
mod matte_theme;
mod matte_ui;
mod mcp;
mod native_files;
mod native_session;
mod profile_settings;
mod settings;
pub mod ssh;
mod stream;
mod tray;
mod vvyc;
mod vvyc_relay;
mod webview2_runtime;
mod window;
mod window_style;

pub fn run_window() {
    piulink_host_core::product::migrate_windows_product_dirs();
    // Default shell is the VVYC UI. Functions stay in `feature` so later
    // PiuLink updates can be synced without taking their window.
    // `--classic-ui` / `--original-ui` keep the original Win32 workbench.
    // `--piulink-ui` opens the PiuLink compatibility window.
    if wants_classic_ui() {
        window::run();
    } else {
        matte_ui::run_matte_window();
    }
}

fn wants_classic_ui() -> bool {
    std::env::args_os().any(|arg| arg == "--classic-ui" || arg == "--original-ui")
        || matches!(
            std::env::var("VVYC_CLIENT_UI")
                .ok()
                .as_deref()
                .map(str::trim)
                .map(str::to_ascii_lowercase)
                .as_deref(),
            Some("classic" | "original")
        )
}

pub fn run_cli() -> std::process::ExitCode {
    piulink_host_core::product::migrate_windows_product_dirs();
    cli::run()
}

pub fn run_cli_from_gui_host() -> std::process::ExitCode {
    piulink_host_core::product::migrate_windows_product_dirs();
    cli::attach_parent_console_preserving_stdio();
    cli::run_with_skip(2)
}
