//! UI-agnostic client features.
//!
//! PiuLink function updates land in `commands`, `devices`, `stream`, `settings`
//! and `vvyc`. Every window talks to those layers through this module, so VVYC
//! can keep its own UI while later syncing functions from PiuLink.

use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Sender;

use crate::commands::{Action, Answer, Backend, Device, Prompt, Reply, StreamSettings};
use crate::vvyc::CloudHost;

pub struct AccountSync {
    pub email: String,
    pub saved: usize,
    pub hosts: Vec<CloudHost>,
}

pub fn load_devices() -> Result<Vec<Device>, String> {
    load_devices_with(&AtomicBool::new(false))
}

pub fn load_devices_with(cancelled: &AtomicBool) -> Result<Vec<Device>, String> {
    match Backend::call(Action::LoadDevices, cancelled, |_, _| {}) {
        Ok(Reply::Devices(devices)) => Ok(devices),
        Ok(_) => Ok(Vec::new()),
        Err(err) => Err(err),
    }
}

pub fn discover_devices(cancelled: &AtomicBool) -> Result<Vec<Device>, String> {
    match Backend::call(Action::Discover, cancelled, |_, _| {})? {
        Reply::Discovered(devices) => Ok(devices),
        Reply::Cancelled => Err("操作已取消。".into()),
        _ => Err("局域网搜索失败。".into()),
    }
}

pub fn save_device(
    name: String,
    address: String,
    cancelled: &AtomicBool,
    prompt: impl Fn(Prompt, Sender<Answer>) + Send + Sync,
) -> Result<Device, String> {
    match Backend::call(Action::Save(name, address), cancelled, prompt)? {
        Reply::Saved(device) => Ok(device),
        Reply::Cancelled => Err("已取消。".into()),
        _ => Err("设备保存失败。".into()),
    }
}

pub fn login(
    server: &str,
    email: &str,
    password: &str,
    register: bool,
) -> Result<AccountSync, String> {
    let session = crate::vvyc::authenticate(server, email, password, register)?;
    let _ = crate::vvyc::publish_self(&session);
    let saved = crate::vvyc::sync_hosts(&session).unwrap_or(0);
    let hosts = crate::vvyc::list_hosts(&session).unwrap_or_default();
    Ok(AccountSync {
        email: session.email,
        saved,
        hosts,
    })
}

pub fn sync_logged_in_account() -> Result<AccountSync, String> {
    let session = crate::vvyc::load_session().ok_or_else(|| "请先登录。".to_string())?;
    let _ = crate::vvyc::publish_self(&session);
    let saved = crate::vvyc::sync_hosts(&session)?;
    let hosts = crate::vvyc::list_hosts(&session)?;
    Ok(AccountSync {
        email: session.email,
        saved,
        hosts,
    })
}

pub fn account_logged_in() -> bool {
    crate::vvyc::load_session().is_some()
}

pub fn prepare_cloud_target(host: &CloudHost) -> Result<String, String> {
    let session = crate::vvyc::load_session().ok_or_else(|| "请先登录。".to_string())?;
    let input = crate::vvyc::prepare_cloud_host(&session, host)?;
    find_saved_target(&host.name, &input)
}

pub fn find_saved_target(name: &str, input: &str) -> Result<String, String> {
    let devices = load_devices()?;
    devices
        .iter()
        .find(|device| device_address_matches(&device.address, input))
        .or_else(|| devices.iter().find(|device| device.name == name))
        .map(|device| device.target().to_string())
        .ok_or_else(|| "设备已准备，但还没有出现在本机列表中。".to_string())
}

pub fn device_address_matches(device_address: &str, needle: &str) -> bool {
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

pub fn default_stream_settings() -> StreamSettings {
    crate::devices::load_default_stream_settings()
}

pub fn save_default_stream_settings(settings: &StreamSettings) -> Result<(), String> {
    crate::devices::save_default_stream_settings(settings)
}

pub fn extra_connect_ports() -> Vec<u16> {
    crate::devices::extra_connect_ports()
}

pub fn load_rendezvous_servers() -> Vec<String> {
    crate::devices::load_rendezvous_servers()
}

pub fn scan_lan_presence(
    cancelled: &AtomicBool,
) -> Result<(Vec<Device>, Vec<String>), String> {
    let discovered = discover_devices(cancelled)?;
    let saved = load_devices_with(cancelled).unwrap_or_default();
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
            device_address_matches(&device.address, item)
                || device_address_matches(device.target(), item)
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
    let next = std::sync::atomic::AtomicUsize::new(0);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        for _ in 0..addresses.len().min(16) {
            let next = &next;
            let addresses = &addresses;
            let tx = tx.clone();
            scope.spawn(move || {
                while let Some(address) =
                    addresses.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                {
                    if crate::native_session::probe_port(
                        address,
                        std::time::Duration::from_millis(700),
                    )
                    .is_ok()
                    {
                        let _ = tx.send(address.clone());
                    }
                }
            });
        }
    });
    drop(tx);
    rx.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::device_address_matches;

    #[test]
    fn address_match_requires_the_same_host() {
        assert!(device_address_matches("10.0.0.6:58989", "10.0.0.6:58989"));
        assert!(device_address_matches("10.0.0.6:58989", "10.0.0.6"));
        assert!(!device_address_matches("10.0.0.6:58989", "10.0.0.8"));
        assert!(!device_address_matches("", "10.0.0.6"));
    }
}
