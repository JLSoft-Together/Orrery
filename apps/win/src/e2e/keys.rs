use e2e_proto::ErrorBody;
use gpui::{Keystroke, Modifiers};

pub fn key_name(raw: &str) -> String {
    let lower = raw.to_ascii_lowercase();
    match lower.as_str() {
        "arrowleft" => "left".into(),
        "arrowright" => "right".into(),
        "arrowup" => "up".into(),
        "arrowdown" => "down".into(),
        "esc" => "escape".into(),
        "return" => "enter".into(),
        "del" => "delete".into(),
        "pgup" => "pageup".into(),
        "pgdn" => "pagedown".into(),
        " " => "space".into(),
        _ if raw.chars().count() == 1 => raw.to_lowercase(),
        _ => lower,
    }
}

pub fn parse_combo(combo: &str) -> Result<Keystroke, ErrorBody> {
    let mut m = Modifiers::default();
    let mut key: Option<String> = None;
    let parts: Vec<&str> = if combo.ends_with('+') && combo.len() > 1 {
        let head = &combo[..combo.len() - 1];
        head.split('+').filter(|p| !p.is_empty()).chain(std::iter::once("+")).collect()
    } else {
        combo.split('+').collect()
    };
    for p in parts {
        match p.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => m.control = true,
            "alt" | "option" | "opt" => m.alt = true,
            "shift" => m.shift = true,
            "cmd" | "command" | "meta" | "win" | "super" => m.platform = true,
            "" => return Err(ErrorBody::bad_args(format!("bad combo {combo}"))),
            _ => {
                if key.replace(key_name(p)).is_some() {
                    return Err(ErrorBody::bad_args(format!("two keys in combo {combo}")));
                }
            }
        }
    }
    let key = key.ok_or_else(|| ErrorBody::bad_args(format!("no key in combo {combo}")))?;
    let printable = key.chars().count() == 1 && !m.control && !m.alt && !m.platform;
    let key_char = printable.then(|| if m.shift { key.to_uppercase() } else { key.clone() });
    Ok(Keystroke { modifiers: m, key, key_char })
}

pub fn char_stroke(c: char) -> Keystroke {
    let s = c.to_string();
    let key = if c == ' ' { "space".to_owned() } else { s.to_lowercase() };
    Keystroke { modifiers: Modifiers::default(), key, key_char: Some(s) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_modifiers_and_names() {
        let k = parse_combo("Ctrl+K").unwrap();
        assert!(k.modifiers.control && !k.modifiers.shift);
        assert_eq!((k.key.as_str(), k.key_char.as_deref()), ("k", None));
        let k = parse_combo("Cmd+Shift+P").unwrap();
        assert!(k.modifiers.platform && k.modifiers.shift);
        assert_eq!(k.key, "p");
        let k = parse_combo("Alt+ArrowLeft").unwrap();
        assert!(k.modifiers.alt);
        assert_eq!(k.key, "left");
    }

    #[test]
    fn bare_keys_carry_a_char_only_when_printable() {
        assert_eq!(parse_combo("a").unwrap().key_char.as_deref(), Some("a"));
        assert_eq!(parse_combo("Shift+a").unwrap().key_char.as_deref(), Some("A"));
        assert_eq!(parse_combo("Enter").unwrap().key_char, None);
        assert_eq!(parse_combo("Escape").unwrap().key, "escape");
    }

    #[test]
    fn plus_key_and_errors() {
        assert_eq!(parse_combo("Ctrl++").unwrap().key, "+");
        assert!(parse_combo("Ctrl").is_err());
        assert!(parse_combo("a+b").is_err());
        assert!(parse_combo("").is_err());
    }

    #[test]
    fn char_stroke_keeps_vietnamese_char() {
        let k = char_stroke('Ạ');
        assert_eq!(k.key_char.as_deref(), Some("Ạ"));
        assert_eq!(k.key, "ạ");
        assert_eq!(char_stroke(' ').key, "space");
    }
}
