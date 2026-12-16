use std::io;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteKeyW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_BINARY, REG_OPTION_NON_VOLATILE, REG_SZ,
};

use super::win::{approved_bytes, installer_may_rewrite, run_value, state_from_registry, APPROVED_KEY, RUN_KEY};
use super::State;

#[derive(Clone, Copy, Debug)]
pub struct Keys<'a> {
    pub run: &'a str,
    pub approved: &'a str,
}

pub const KEYS: Keys<'static> = Keys { run: RUN_KEY, approved: APPROVED_KEY };

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn invalid(what: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, what)
}

fn check(code: u32) -> io::Result<()> {
    if code == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(code as i32))
    }
}

struct Key(HKEY);

impl Key {
    fn open(path: &str, access: u32) -> io::Result<Option<Key>> {
        let path = wide(path);
        let mut out: HKEY = null_mut();
        match unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, access, &mut out) } {
            ERROR_FILE_NOT_FOUND => Ok(None),
            code => check(code).map(|_| Some(Key(out))),
        }
    }

    fn create(path: &str) -> io::Result<Key> {
        let path = wide(path);
        let mut out: HKEY = null_mut();
        let code = unsafe { RegCreateKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, null(), REG_OPTION_NON_VOLATILE, KEY_SET_VALUE | KEY_READ, null(), &mut out, null_mut()) };
        check(code).map(|_| Key(out))
    }

    fn read(&self, name: &str, want: u32) -> Option<Vec<u8>> {
        let name = wide(name);
        let (mut kind, mut len) = (0u32, 0u32);
        if unsafe { RegQueryValueExW(self.0, name.as_ptr(), null(), &mut kind, null_mut(), &mut len) } != ERROR_SUCCESS || kind != want {
            return None;
        }
        let mut buf = vec![0u8; len as usize];
        if unsafe { RegQueryValueExW(self.0, name.as_ptr(), null(), &mut kind, buf.as_mut_ptr(), &mut len) } != ERROR_SUCCESS {
            return None;
        }
        buf.truncate(len as usize);
        Some(buf)
    }

    fn read_string(&self, name: &str) -> Option<String> {
        let bytes = self.read(name, REG_SZ)?;
        let units: Vec<u16> = bytes.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|u| *u != 0).collect();
        Some(String::from_utf16_lossy(&units))
    }

    fn write(&self, name: &str, kind: u32, data: &[u8]) -> io::Result<()> {
        let name = wide(name);
        check(unsafe { RegSetValueExW(self.0, name.as_ptr(), 0, kind, data.as_ptr(), data.len() as u32) })
    }

    fn remove(&self, name: &str) -> io::Result<()> {
        let name = wide(name);
        match unsafe { RegDeleteValueW(self.0, name.as_ptr()) } {
            ERROR_FILE_NOT_FOUND => Ok(()),
            code => check(code),
        }
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        unsafe { RegCloseKey(self.0) };
    }
}

fn read_pair(keys: &Keys, name: &str) -> io::Result<(Option<String>, Option<Vec<u8>>)> {
    let run = Key::open(keys.run, KEY_READ)?.and_then(|k| k.read_string(name));
    let approved = Key::open(keys.approved, KEY_READ)?.and_then(|k| k.read(name, REG_BINARY));
    Ok((run, approved))
}

pub fn raw(keys: &Keys, name: &str) -> io::Result<(Option<String>, Option<Vec<u8>>)> {
    read_pair(keys, name)
}

pub fn state(keys: &Keys, name: &str, exe: &str) -> io::Result<State> {
    let (run, approved) = read_pair(keys, name)?;
    Ok(state_from_registry(run.as_deref(), approved.as_deref(), exe))
}

fn units(text: &str) -> Vec<u8> {
    wide(text).iter().flat_map(|u| u.to_le_bytes()).collect()
}

pub fn enable(keys: &Keys, name: &str, exe: &str) -> io::Result<()> {
    let value = run_value(exe).ok_or_else(|| invalid("exe path"))?;
    Key::create(keys.run)?.write(name, REG_SZ, &units(&value))?;
    Key::create(keys.approved)?.write(name, REG_BINARY, &approved_bytes(true, 0))
}

pub fn disable(keys: &Keys, name: &str) -> io::Result<()> {
    if let Some(k) = Key::open(keys.run, KEY_SET_VALUE)? {
        k.remove(name)?;
    }
    if let Some(k) = Key::open(keys.approved, KEY_SET_VALUE)? {
        k.remove(name)?;
    }
    Ok(())
}

pub fn rewrite_if_own(keys: &Keys, name: &str, exe: &str, own_install_dirs: &[&str]) -> io::Result<bool> {
    let (run, approved) = read_pair(keys, name)?;
    let want = run_value(exe).ok_or_else(|| invalid("exe path"))?;
    if run.as_deref() == Some(want.as_str()) || !installer_may_rewrite(run.as_deref(), approved.as_deref(), own_install_dirs) {
        return Ok(false);
    }
    Key::create(keys.run)?.write(name, REG_SZ, &units(&want))?;
    Ok(true)
}

pub fn delete_test_keys(keys: &Keys) {
    let parent = keys.run.rsplit_once('\\').map(|(p, _)| p.to_owned());
    let all = [Some(keys.run.to_owned()), Some(keys.approved.to_owned()), parent, Some(r"Software\OrreryTest".to_owned())];
    for path in all.into_iter().flatten() {
        let path = wide(&path);
        unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, path.as_ptr()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_keys(tag: &str) -> (String, String) {
        let base = format!(r"Software\OrreryTest\autostart-{tag}-{}", std::process::id());
        (format!(r"{base}\Run"), format!(r"{base}\Approved"))
    }

    #[test]
    fn registry_round_trip_with_task_manager_switch() {
        let (run, approved) = temp_keys("a");
        let keys = Keys { run: &run, approved: &approved };
        let exe = r"C:\Orrery\Orrery.exe";
        assert_eq!(state(&keys, "Orrery", exe).unwrap(), State::Off);
        enable(&keys, "Orrery", exe).unwrap();
        assert_eq!(state(&keys, "Orrery", exe).unwrap(), State::On);
        assert_eq!(raw(&keys, "Orrery").unwrap().0.as_deref(), Some("\"C:\\Orrery\\Orrery.exe\" --hidden"));
        Key::create(keys.approved).unwrap().write("Orrery", REG_BINARY, &approved_bytes(false, 1)).unwrap();
        assert_eq!(state(&keys, "Orrery", exe).unwrap(), State::Off);
        assert!(!rewrite_if_own(&keys, "Orrery", r"C:\Orrery\New.exe", &[r"C:\Orrery"]).unwrap());
        enable(&keys, "Orrery", exe).unwrap();
        assert_eq!(state(&keys, "Orrery", exe).unwrap(), State::On);
        assert!(rewrite_if_own(&keys, "Orrery", r"C:\Orrery\New.exe", &[r"C:\Orrery"]).unwrap());
        assert_eq!(state(&keys, "Orrery", r"C:\Orrery\New.exe").unwrap(), State::On);
        disable(&keys, "Orrery").unwrap();
        disable(&keys, "Orrery").unwrap();
        assert_eq!(state(&keys, "Orrery", exe).unwrap(), State::Off);
        delete_test_keys(&keys);
        assert!(enable(&keys, "Orrery", "").is_err());
        delete_test_keys(&keys);
    }
}
