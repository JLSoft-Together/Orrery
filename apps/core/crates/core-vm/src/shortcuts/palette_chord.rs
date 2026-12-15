use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaletteChordEvent {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub ctrl_key: bool,
    #[serde(default)]
    pub meta_key: bool,
    #[serde(default)]
    pub alt_key: bool,
    #[serde(default)]
    pub shift_key: bool,
}

pub fn is_term_palette_chord(e: &PaletteChordEvent, mac: bool) -> bool {
    if e.alt_key || !e.shift_key || e.key.to_lowercase() != "k" {
        return false;
    }
    if mac {
        e.meta_key && !e.ctrl_key
    } else {
        e.ctrl_key && !e.meta_key
    }
}
