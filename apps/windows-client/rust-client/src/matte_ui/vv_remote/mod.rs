mod actions;
mod state;
mod ui;

pub(crate) use actions::{handle_event, spawn_account_sync, VvRemoteEvent};
pub(crate) use state::VvRemoteState;
pub(crate) use ui::{ModeSwitch, VvRemoteHome, VV_REMOTE_CSS};
