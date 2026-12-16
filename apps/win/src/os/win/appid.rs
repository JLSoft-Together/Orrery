use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
use windows::core::HSTRING;

pub fn set(aumid: &str, display: &str) {
    if aumid.is_empty() || aumid.len() > 128 || aumid.contains(['\\', '/']) || aumid.chars().any(char::is_control) {
        return;
    }
    if let Err(e) = unsafe { SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(aumid)) } {
        eprintln!("orrery-win: set app id: {e}");
    }
    let path = format!("Software\\Classes\\AppUserModelId\\{aumid}");
    match windows_registry::CURRENT_USER.create(path) {
        Ok(key) => {
            if let Err(e) = key.set_string("DisplayName", display) {
                eprintln!("orrery-win: app id display name: {e}");
            }
        }
        Err(e) => eprintln!("orrery-win: app id key: {e}"),
    }
}
