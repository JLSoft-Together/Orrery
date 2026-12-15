use gpui::Keystroke;

fn mod_param(ks: &Keystroke) -> u8 {
    1 + u8::from(ks.modifiers.shift) + 2 * u8::from(ks.modifiers.alt) + 4 * u8::from(ks.modifiers.control)
}

fn csi(final_byte: char, ks: &Keystroke, app_cursor: bool) -> Vec<u8> {
    let m = mod_param(ks);
    if m > 1 {
        format!("\x1b[1;{m}{final_byte}").into_bytes()
    } else if app_cursor {
        format!("\x1bO{final_byte}").into_bytes()
    } else {
        format!("\x1b[{final_byte}").into_bytes()
    }
}

fn tilde(n: u8, ks: &Keystroke) -> Vec<u8> {
    let m = mod_param(ks);
    if m > 1 { format!("\x1b[{n};{m}~").into_bytes() } else { format!("\x1b[{n}~").into_bytes() }
}

pub fn encode(ks: &Keystroke, app_cursor: bool) -> Option<Vec<u8>> {
    let key = ks.key.as_str();
    let mods = ks.modifiers;
    if mods.platform {
        return None;
    }
    if mods.control && key.chars().count() == 1 {
        let c = key.chars().next()?;
        let byte = match c {
            'a'..='z' => Some(c as u8 - b'a' + 1),
            '@' | ' ' | '2' => Some(0),
            '[' => Some(0x1b),
            '\u{5c}' => Some(0x1c),
            ']' => Some(0x1d),
            '^' | '6' => Some(0x1e),
            '_' | '-' | '/' => Some(0x1f),
            _ => None,
        };
        if let Some(b) = byte {
            let mut out = Vec::new();
            if mods.alt {
                out.push(0x1b);
            }
            out.push(b);
            return Some(out);
        }
    }
    let named: Option<Vec<u8>> = match key {
        "enter" => Some(if mods.alt { b"\x1b\r".to_vec() } else { b"\r".to_vec() }),
        "escape" => Some(vec![0x1b]),
        "backspace" => Some(if mods.control {
            vec![0x08]
        } else if mods.alt {
            vec![0x1b, 0x7f]
        } else {
            vec![0x7f]
        }),
        "tab" => Some(if mods.shift { b"\x1b[Z".to_vec() } else { b"\t".to_vec() }),
        "space" => {
            if mods.control {
                Some(vec![0])
            } else if mods.alt {
                Some(b"\x1b ".to_vec())
            } else {
                return None;
            }
        }
        "up" => Some(csi('A', ks, app_cursor)),
        "down" => Some(csi('B', ks, app_cursor)),
        "right" => Some(csi('C', ks, app_cursor)),
        "left" => Some(csi('D', ks, app_cursor)),
        "home" => Some(csi('H', ks, app_cursor)),
        "end" => Some(csi('F', ks, app_cursor)),
        "insert" => Some(tilde(2, ks)),
        "delete" => Some(tilde(3, ks)),
        "pageup" => Some(tilde(5, ks)),
        "pagedown" => Some(tilde(6, ks)),
        "f1" => Some(b"\x1bOP".to_vec()),
        "f2" => Some(b"\x1bOQ".to_vec()),
        "f3" => Some(b"\x1bOR".to_vec()),
        "f4" => Some(b"\x1bOS".to_vec()),
        "f5" => Some(tilde(15, ks)),
        "f6" => Some(tilde(17, ks)),
        "f7" => Some(tilde(18, ks)),
        "f8" => Some(tilde(19, ks)),
        "f9" => Some(tilde(20, ks)),
        "f10" => Some(tilde(21, ks)),
        "f11" => Some(tilde(23, ks)),
        "f12" => Some(tilde(24, ks)),
        _ => None,
    };
    if named.is_some() {
        return named;
    }
    if !mods.alt {
        return None;
    }
    let text = ks.key_char.as_deref()?;
    let mut out = vec![0x1b];
    out.extend_from_slice(text.as_bytes());
    Some(out)
}
