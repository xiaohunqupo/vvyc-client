mod actions;
mod state;
mod ui;

/// VV远程 product version, independent of the PiuLink base version.
pub(crate) const VV_REMOTE_VERSION: &str = "0.1.0";

pub(crate) use actions::{ensure_presence_loop, handle_event, spawn_account_sync, VvRemoteEvent};
pub(crate) use state::{persist_client_lock_on_exit, VvRemoteState};
#[cfg(test)]
pub(crate) use state::{ProductMode, VvPane};
pub(crate) use ui::{ModeSwitch, VvOverlay, VvRemoteHome, VvTitleActions, VV_REMOTE_CSS};
