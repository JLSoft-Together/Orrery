use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegOpenKeyExW, RegSetValueExW,
};
use windows::core::{HSTRING, PCWSTR};

pub fn set_string(subkey: &str, name: Option<&str>, value: &str) -> Result<(), String> {
    unsafe {
        let mut key = HKEY::default();
        let sub = HSTRING::from(subkey);
        let rc = RegCreateKeyExW(HKEY_CURRENT_USER, &sub, None, PCWSTR::null(), REG_OPTION_NON_VOLATILE, KEY_WRITE, None, &mut key, None);
        if rc != ERROR_SUCCESS {
            return Err(format!("RegCreateKeyExW {subkey}: {}", rc.0));
        }
        let name_h = name.map(HSTRING::from);
        let name_p = name_h.as_ref().map_or(PCWSTR::null(), |n| PCWSTR(n.as_ptr()));
        let data: Vec<u16> = value.encode_utf16().chain(Some(0)).collect();
        let bytes = std::slice::from_raw_parts(data.as_ptr() as *const u8, data.len() * 2);
        let rc = RegSetValueExW(key, name_p, None, REG_SZ, Some(bytes));
        let _ = RegCloseKey(key);
        if rc != ERROR_SUCCESS {
            return Err(format!("RegSetValueExW {subkey}: {}", rc.0));
        }
        Ok(())
    }
}

pub fn delete_tree(subkey: &str) -> bool {
    unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(subkey)) == ERROR_SUCCESS }
}

pub fn exists(subkey: &str) -> bool {
    unsafe {
        let mut key = HKEY::default();
        let rc = RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(subkey), None, KEY_READ, &mut key);
        if rc == ERROR_SUCCESS {
            let _ = RegCloseKey(key);
            true
        } else {
            false
        }
    }
}
