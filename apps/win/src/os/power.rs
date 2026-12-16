pub const PBT_APMSUSPEND: u32 = 0x4;
pub const PBT_APMRESUMESUSPEND: u32 = 0x7;
pub const PBT_APMRESUMEAUTOMATIC: u32 = 0x12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerEvent {
    Suspend,
    Resume,
}

pub fn from_wparam(code: u32) -> Option<PowerEvent> {
    match code {
        PBT_APMSUSPEND => Some(PowerEvent::Suspend),
        PBT_APMRESUMESUSPEND | PBT_APMRESUMEAUTOMATIC => Some(PowerEvent::Resume),
        _ => None,
    }
}

pub fn line(ev: PowerEvent) -> String {
    match ev {
        PowerEvent::Suspend => "power: system sleep (no action)".to_owned(),
        PowerEvent::Resume => "power: system wake (no reattach, no resync)".to_owned(),
    }
}

pub fn handle_with(ev: PowerEvent, log: &mut dyn FnMut(String)) {
    log(line(ev));
}

pub fn on_event(ev: PowerEvent) {
    handle_with(ev, &mut |s| crate::boot::log::line(&s));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_map_to_suspend_and_resume_only() {
        assert_eq!(from_wparam(PBT_APMSUSPEND), Some(PowerEvent::Suspend));
        assert_eq!(from_wparam(PBT_APMRESUMESUSPEND), Some(PowerEvent::Resume));
        assert_eq!(from_wparam(PBT_APMRESUMEAUTOMATIC), Some(PowerEvent::Resume));
        for other in [0, 0x6, 0xA, 0x8013] {
            assert_eq!(from_wparam(other), None, "{other}");
        }
    }

    #[test]
    fn events_only_log_one_line_each() {
        for ev in [PowerEvent::Suspend, PowerEvent::Resume] {
            let mut lines = Vec::new();
            handle_with(ev, &mut |s| lines.push(s));
            assert_eq!(lines.len(), 1);
            assert!(lines[0].starts_with("power:"));
        }
        assert!(line(PowerEvent::Resume).contains("no reattach") && line(PowerEvent::Resume).contains("no resync"));
    }
}
