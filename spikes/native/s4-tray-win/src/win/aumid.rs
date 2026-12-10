use super::reg;
use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
use windows::core::HSTRING;

pub const AUMID: &str = "dev.ccm.monitor.s4spike";
pub const DISPLAY_NAME: &str = "Orrery S4 spike";

fn aumid_key() -> String {
    format!("Software\\Classes\\AppUserModelId\\{AUMID}")
}

fn protocol_key() -> String {
    format!("Software\\Classes\\{}", crate::link::SCHEME)
}

pub fn init_process() -> windows::core::Result<()> {
    unsafe { SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(AUMID)) }
}

pub fn register() -> Result<(), String> {
    reg::set_string(&aumid_key(), Some("DisplayName"), DISPLAY_NAME)
}

pub fn unregister() -> bool {
    reg::delete_tree(&aumid_key())
}

pub fn registered() -> bool {
    reg::exists(&aumid_key())
}

pub fn register_protocol(exe: &str) -> Result<(), String> {
    let root = protocol_key();
    reg::set_string(&root, None, "URL:Orrery S4 spike")?;
    reg::set_string(&root, Some("URL Protocol"), "")?;
    reg::set_string(&format!("{root}\\shell\\open\\command"), None, &format!("\"{exe}\" \"%1\""))
}

pub fn unregister_protocol() -> bool {
    reg::delete_tree(&protocol_key())
}
