use gpui::SharedString;

pub fn e2e_id(kind: &str, name: &str) -> SharedString {
    SharedString::from(format!("kit.{kind}.{name}"))
}

pub fn e2e_part(kind: &str, name: &str, part: &str) -> SharedString {
    SharedString::from(format!("kit.{kind}.{name}.{part}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_dotted_and_stable() {
        assert_eq!(e2e_id("button", "save"), "kit.button.save");
        assert_eq!(e2e_part("dialog", "quit", "ok"), "kit.dialog.quit.ok");
    }
}
