//! One-time move of leftover VVRemote registry and startup names onto vvyc.

#[cfg(windows)]
pub fn migrate_windows_registry() {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

    copy_key_if_missing(HKEY_LOCAL_MACHINE, r"Software\VVRemote", r"Software\vvyc");
    copy_key_if_missing(HKEY_CURRENT_USER, r"Software\VVRemote", r"Software\vvyc");
    migrate_run_value("VVRemote", crate::product::CLIENT_AUTOSTART);
    migrate_run_value("VVRemoteHost", crate::product::HOST_AUTOSTART);
    migrate_run_value("VVRemote Host", crate::product::HOST_AUTOSTART);
    migrate_run_value("VVRemote Client", crate::product::CLIENT_AUTOSTART);
}

#[cfg(not(windows))]
pub fn migrate_windows_registry() {}

#[cfg(windows)]
fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn key_exists(root: windows_sys::Win32::System::Registry::HKEY, path: &str) -> bool {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{RegCloseKey, RegOpenKeyExW, KEY_READ};
    let mut key = std::ptr::null_mut();
    let status = unsafe { RegOpenKeyExW(root, wide(path).as_ptr(), 0, KEY_READ, &mut key) };
    if status == ERROR_SUCCESS {
        unsafe { RegCloseKey(key) };
        true
    } else {
        false
    }
}

#[cfg(windows)]
fn copy_key_if_missing(
    root: windows_sys::Win32::System::Registry::HKEY,
    legacy: &str,
    current: &str,
) {
    if key_exists(root, current) || !key_exists(root, legacy) {
        return;
    }
    if copy_key(root, legacy, current).is_ok() {
        delete_key(root, legacy);
    }
}

#[cfg(windows)]
fn copy_key(
    root: windows_sys::Win32::System::Registry::HKEY,
    source: &str,
    destination: &str,
) -> Result<(), u32> {
    use windows_sys::Win32::Foundation::{ERROR_NO_MORE_ITEMS, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegEnumKeyExW, RegEnumValueW, RegOpenKeyExW, RegSetValueExW,
        HKEY, KEY_READ, KEY_WRITE, REG_OPTION_NON_VOLATILE,
    };

    let mut source_key: HKEY = std::ptr::null_mut();
    let open = unsafe { RegOpenKeyExW(root, wide(source).as_ptr(), 0, KEY_READ, &mut source_key) };
    if open != ERROR_SUCCESS {
        return Err(open);
    }
    let mut dest_key: HKEY = std::ptr::null_mut();
    let created = unsafe {
        RegCreateKeyExW(
            root,
            wide(destination).as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_READ | KEY_WRITE,
            std::ptr::null(),
            &mut dest_key,
            std::ptr::null_mut(),
        )
    };
    if created != ERROR_SUCCESS {
        unsafe { RegCloseKey(source_key) };
        return Err(created);
    }

    let mut index = 0u32;
    loop {
        let mut name = [0u16; 256];
        let mut name_len = name.len() as u32;
        let mut value_type = 0u32;
        let mut data = vec![0u8; 4096];
        let mut data_len = data.len() as u32;
        let status = unsafe {
            RegEnumValueW(
                source_key,
                index,
                name.as_mut_ptr(),
                &mut name_len,
                std::ptr::null(),
                &mut value_type,
                data.as_mut_ptr(),
                &mut data_len,
            )
        };
        if status == ERROR_NO_MORE_ITEMS {
            break;
        }
        if status != ERROR_SUCCESS {
            unsafe {
                RegCloseKey(dest_key);
                RegCloseKey(source_key);
            }
            return Err(status);
        }
        let write = unsafe {
            RegSetValueExW(
                dest_key,
                name.as_ptr(),
                0,
                value_type,
                data.as_ptr(),
                data_len,
            )
        };
        if write != ERROR_SUCCESS {
            unsafe {
                RegCloseKey(dest_key);
                RegCloseKey(source_key);
            }
            return Err(write);
        }
        index += 1;
    }

    let mut index = 0u32;
    loop {
        let mut name = [0u16; 256];
        let mut name_len = name.len() as u32;
        let status = unsafe {
            RegEnumKeyExW(
                source_key,
                index,
                name.as_mut_ptr(),
                &mut name_len,
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        if status == ERROR_NO_MORE_ITEMS {
            break;
        }
        if status != ERROR_SUCCESS {
            unsafe {
                RegCloseKey(dest_key);
                RegCloseKey(source_key);
            }
            return Err(status);
        }
        let child = String::from_utf16_lossy(&name[..name_len as usize]);
        unsafe {
            RegCloseKey(dest_key);
            RegCloseKey(source_key);
        }
        copy_key(
            root,
            &format!("{source}\\{child}"),
            &format!("{destination}\\{child}"),
        )?;
        let reopen_source =
            unsafe { RegOpenKeyExW(root, wide(source).as_ptr(), 0, KEY_READ, &mut source_key) };
        let reopen_dest = unsafe {
            RegCreateKeyExW(
                root,
                wide(destination).as_ptr(),
                0,
                std::ptr::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_READ | KEY_WRITE,
                std::ptr::null(),
                &mut dest_key,
                std::ptr::null_mut(),
            )
        };
        if reopen_source != ERROR_SUCCESS || reopen_dest != ERROR_SUCCESS {
            return Err(if reopen_source != ERROR_SUCCESS {
                reopen_source
            } else {
                reopen_dest
            });
        }
        index += 1;
    }

    unsafe {
        RegCloseKey(dest_key);
        RegCloseKey(source_key);
    }
    Ok(())
}

#[cfg(windows)]
fn delete_key(root: windows_sys::Win32::System::Registry::HKEY, path: &str) {
    use windows_sys::Win32::System::Registry::RegDeleteTreeW;
    unsafe {
        let _ = RegDeleteTreeW(root, wide(path).as_ptr());
    }
}

#[cfg(windows)]
fn migrate_run_value(legacy: &str, current: &str) {
    use windows_sys::Win32::Foundation::{ERROR_SUCCESS, ERROR_FILE_NOT_FOUND};
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
        HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_SZ,
    };

    let subkey = wide(r"Software\Microsoft\Windows\CurrentVersion\Run");
    let mut key = std::ptr::null_mut();
    let open = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_READ | KEY_SET_VALUE,
            &mut key,
        )
    };
    if open != ERROR_SUCCESS {
        return;
    }
    let current_name = wide(current);
    let mut existing_type = 0u32;
    let mut existing_len = 0u32;
    let current_status = unsafe {
        RegQueryValueExW(
            key,
            current_name.as_ptr(),
            std::ptr::null(),
            &mut existing_type,
            std::ptr::null_mut(),
            &mut existing_len,
        )
    };
    if current_status == ERROR_SUCCESS {
        unsafe { RegCloseKey(key) };
        return;
    }
    let legacy_name = wide(legacy);
    let mut value_type = 0u32;
    let mut data = vec![0u8; 2048];
    let mut data_len = data.len() as u32;
    let legacy_status = unsafe {
        RegQueryValueExW(
            key,
            legacy_name.as_ptr(),
            std::ptr::null(),
            &mut value_type,
            data.as_mut_ptr(),
            &mut data_len,
        )
    };
    if legacy_status == ERROR_SUCCESS && value_type == REG_SZ {
        let write = unsafe {
            RegSetValueExW(
                key,
                current_name.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr(),
                data_len,
            )
        };
        if write == ERROR_SUCCESS {
            let _ = unsafe { RegDeleteValueW(key, legacy_name.as_ptr()) };
        }
    } else if legacy_status != ERROR_FILE_NOT_FOUND && legacy_status != ERROR_SUCCESS {
        // Leave the legacy value in place when it cannot be read cleanly.
    }
    unsafe { RegCloseKey(key) };
}
