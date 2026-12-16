use super::*;

pub(super) fn js_slice(s: &str, max: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(max).collect();
    String::from_utf16_lossy(&units)
}

pub(super) fn id_str(v: &Value) -> Option<&str> {
    v.as_str().filter(|s| !s.is_empty() && js_len(s) <= MAX_ID)
}

pub(super) fn parse_option(v: &Value) -> Option<Opt> {
    let index = v.get("index")?.as_f64().filter(|n| n.fract() == 0.0 && (0.0..=99.0).contains(n))? as u8;
    let label = v.get("label")?.as_str()?;
    Some(Opt { index, label: js_slice(label, MAX_LABEL) })
}

pub(super) fn parse_entry(v: &Value) -> Option<Entry> {
    let pane_key = id_str(v.get("paneKey")?)?;
    let sig = id_str(v.get("sig")?)?;
    let (title, place) = (v.get("title")?.as_str()?, v.get("place")?.as_str()?);
    let terminal_id = match v.get("terminalId") {
        None => None,
        Some(t) => Some(t.as_str().filter(|s| js_len(s) <= MAX_ID)?).filter(|s| !s.is_empty()),
    };
    let options = v.get("options").and_then(Value::as_array).and_then(|raw| {
        let parsed: Vec<Opt> = raw.iter().map(parse_option).collect::<Option<_>>()?;
        let unique: HashSet<u8> = parsed.iter().map(|o| o.index).collect();
        (!parsed.is_empty() && parsed.len() <= MAX_ANSWERS && unique.len() == parsed.len()).then_some(parsed)
    });
    Some(Entry { pane_key: pane_key.into(), sig: sig.into(), terminal_id: terminal_id.map(str::to_owned), title: js_slice(title, MAX_TEXT), place: js_slice(place, MAX_TEXT), options })
}

pub fn parse_sync(v: &Value) -> Option<Sync> {
    let enabled = v.get("enabled")?.as_bool()?;
    let label = |k: &str| v.get(k).and_then(Value::as_str).filter(|s| js_len(s) <= MAX_LABEL).map(str::to_owned);
    let (open, dismiss) = (label("open")?, label("dismiss")?);
    let raw = v.get("entries")?.as_array().filter(|a| a.len() <= MAX_ENTRIES)?;
    let entries = raw.iter().map(parse_entry).collect::<Option<Vec<_>>>()?;
    Some(Sync { enabled, open, dismiss, entries })
}

pub fn tag_for(e: &Entry) -> String {
    match &e.terminal_id {
        Some(t) => tag_of(&format!("waiting:{t}")),
        None => tag_of(&format!("menu:{}", e.pane_key)),
    }
}
