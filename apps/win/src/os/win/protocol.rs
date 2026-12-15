use crate::os::links::protocol_values;

pub fn register() {
    let Ok(exe) = std::env::current_exe() else { return };
    let Some(values) = protocol_values(&exe.to_string_lossy()) else { return };
    for v in values {
        let res = windows_registry::CURRENT_USER.create(&v.key).and_then(|k| k.set_string(v.name, &v.value));
        if let Err(e) = res {
            eprintln!("orrery-win: register protocol {}: {e}", v.key);
            return;
        }
    }
}
