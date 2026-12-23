use core_prefs::PrefOp;

use super::agent_alert::{KEY_CONTEXT, KEY_DONE, KEY_LIMIT, KEY_LOOP, KEY_STUCK, KEY_WAITING};
use super::facts::{KEY_BREAK, KEY_CLICK_MENU, KEY_MENU_TOAST, KEY_NOTIFY};
use crate::bug_report::nudge::KEY_NUDGE;
use crate::core::HostCore;
use crate::remote::secret_gate::PREF as KEY_SECRET;
use crate::term_hub::KEY_SHIM;
use crate::workspace::service::checklist::INTEGRATION_KEY;
use crate::workspace::service::compact::AUTO_KEY;

pub const KEYS: [&str; 15] =
    [KEY_NOTIFY, KEY_BREAK, KEY_CLICK_MENU, KEY_MENU_TOAST, KEY_NUDGE, KEY_SECRET, INTEGRATION_KEY, AUTO_KEY, KEY_STUCK, KEY_LOOP, KEY_CONTEXT, KEY_LIMIT, KEY_WAITING, KEY_DONE, KEY_SHIM];

pub fn set(core: &HostCore, flags: &[(String, bool)]) -> bool {
    let Some(prefs) = core.prefs() else { return false };
    let ops: Vec<PrefOp> = flags
        .iter()
        .filter(|(key, _)| KEYS.contains(&key.as_str()))
        .map(|(key, on)| (key, if *on { "1" } else { "0" }))
        .filter(|(key, value)| prefs.get(key).as_deref() != Some(*value))
        .map(|(key, value)| PrefOp::Set { key: key.clone(), value: value.to_owned() })
        .collect();
    ops.is_empty() || prefs.apply(&ops).is_ok_and(|done| done.rejected.is_empty())
}

#[cfg(test)]
mod tests;
