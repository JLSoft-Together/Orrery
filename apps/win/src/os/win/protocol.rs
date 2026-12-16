use crate::os::agent_link::{AGENT_COMMAND_KEY, Build, agent_values, should_write};
use crate::os::links::{RegValue, protocol_values};

fn write(values: Vec<RegValue>) {
    for v in values {
        let res = windows_registry::CURRENT_USER.create(&v.key).and_then(|k| k.set_string(v.name, &v.value));
        if let Err(e) = res {
            eprintln!("orrery-win: register protocol {}: {e}", v.key);
            return;
        }
    }
}

pub fn register() {
    let Ok(exe) = std::env::current_exe() else { return };
    if let Some(values) = protocol_values(&exe.to_string_lossy()) {
        write(values);
    }
}

fn existing_agent_command() -> Option<String> {
    windows_registry::CURRENT_USER.open(AGENT_COMMAND_KEY).ok()?.get_string("").ok()
}

pub fn register_agent(build: Build, env: Option<&str>) {
    let Ok(exe) = std::env::current_exe() else { return };
    let existing = existing_agent_command();
    if !should_write(build, env, existing.as_deref(), |p| std::path::Path::new(p).exists()) {
        return;
    }
    if let Some(values) = agent_values(&exe.to_string_lossy()) {
        write(values);
    }
}
