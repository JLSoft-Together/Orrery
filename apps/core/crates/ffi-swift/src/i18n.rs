use ui_base::i18n::{host_t, Args, Locale};

fn args_from(json: &str) -> Args {
    let mut args = Args::new();
    let Ok(serde_json::Value::Object(map)) = serde_json::from_str::<serde_json::Value>(json) else { return args };
    for (k, v) in map {
        if k == "n" || k == "count" {
            if let Some(n) = v.as_i64() {
                args = args.plural(n);
            }
        }
        args = match v {
            serde_json::Value::String(s) => args.set(&k, s),
            serde_json::Value::Null => args,
            other => args.set(&k, other),
        };
    }
    args
}

#[uniffi::export]
pub fn i18n_t(locale: String, key: String, args_json: String) -> String {
    let locale = Locale::parse(&locale).unwrap_or(Locale::Vi);
    host_t(locale, &key, &args_from(&args_json))
}

#[cfg(test)]
mod tests {
    use super::i18n_t;

    #[test]
    fn host_keys_resolve_per_locale_with_args() {
        assert_eq!(i18n_t("en".into(), "host.tray.quit".into(), "{}".into()), "Quit");
        assert_eq!(i18n_t("vi".into(), "host.tray.quit".into(), "{}".into()), "Thoát");
        assert_eq!(i18n_t("en".into(), "host.tray.waiting".into(), r#"{"n":3}"#.into()), "Waiting for you (3)");
        assert_eq!(i18n_t("en".into(), "host.desk.backup.title".into(), r#"{"n":1}"#.into()), "Import 1 section and restart Orrery?");
        assert_eq!(i18n_t("en".into(), "host.desk.backup.title".into(), r#"{"n":2}"#.into()), "Import 2 sections and restart Orrery?");
        assert_eq!(i18n_t("en".into(), "host.nope".into(), "".into()), "host.nope");
    }
}
