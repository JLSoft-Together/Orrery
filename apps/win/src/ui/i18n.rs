use gpui::{App, Global, SharedString};
use ui_base::i18n::{Args, Catalog, Locale};

const EN: [&str; 29] = [
    include_str!("../../i18n/en.json"),
    include_str!("../../i18n/p8/en.json"),
    include_str!("../../i18n/p9/en.json"),
    include_str!("../../i18n/p10/en.json"),
    include_str!("../../i18n/p11/en.json"),
    include_str!("../../i18n/r10/en.json"),
    include_str!("../../i18n/p4/en.json"),
    include_str!("../../i18n/p5/en.json"),
    include_str!("../../i18n/g5/en.json"),
    include_str!("../../i18n/w2/en.json"),
    include_str!("../../i18n/w5/en.json"),
    include_str!("../../i18n/w6/en.json"),
    include_str!("../../i18n/w7/en.json"),
    include_str!("../../i18n/w9/en.json"),
    include_str!("../../i18n/w8/en.json"),
    include_str!("../../i18n/w11/en.json"),
    include_str!("../../i18n/w10/en.json"),
    include_str!("../../i18n/s3/en.json"),
    include_str!("../../i18n/s5/en.json"),
    include_str!("../../i18n/w1p/en.json"),
    include_str!("../../i18n/dr/en.json"),
    include_str!("../../i18n/x1/en.json"),
    include_str!("../../i18n/x2/en.json"),
    include_str!("../../i18n/x3/en.json"),
    include_str!("../../i18n/x4/en.json"),
    include_str!("../../i18n/x5/en.json"),
    include_str!("../../i18n/x6/en.json"),
    include_str!("../../i18n/x7/en.json"),
    include_str!("../../i18n/k1/en.json"),
];
const VI: [&str; 29] = [
    include_str!("../../i18n/vi.json"),
    include_str!("../../i18n/p8/vi.json"),
    include_str!("../../i18n/p9/vi.json"),
    include_str!("../../i18n/p10/vi.json"),
    include_str!("../../i18n/p11/vi.json"),
    include_str!("../../i18n/r10/vi.json"),
    include_str!("../../i18n/p4/vi.json"),
    include_str!("../../i18n/p5/vi.json"),
    include_str!("../../i18n/g5/vi.json"),
    include_str!("../../i18n/w2/vi.json"),
    include_str!("../../i18n/w5/vi.json"),
    include_str!("../../i18n/w6/vi.json"),
    include_str!("../../i18n/w7/vi.json"),
    include_str!("../../i18n/w9/vi.json"),
    include_str!("../../i18n/w8/vi.json"),
    include_str!("../../i18n/w11/vi.json"),
    include_str!("../../i18n/w10/vi.json"),
    include_str!("../../i18n/s3/vi.json"),
    include_str!("../../i18n/s5/vi.json"),
    include_str!("../../i18n/w1p/vi.json"),
    include_str!("../../i18n/dr/vi.json"),
    include_str!("../../i18n/x1/vi.json"),
    include_str!("../../i18n/x2/vi.json"),
    include_str!("../../i18n/x3/vi.json"),
    include_str!("../../i18n/x4/vi.json"),
    include_str!("../../i18n/x5/vi.json"),
    include_str!("../../i18n/x6/vi.json"),
    include_str!("../../i18n/x7/vi.json"),
    include_str!("../../i18n/k1/vi.json"),
];

pub const FILES: [(&str, &str); 29] = [
    ("i18n/en.json", "i18n/vi.json"),
    ("i18n/p8/en.json", "i18n/p8/vi.json"),
    ("i18n/p9/en.json", "i18n/p9/vi.json"),
    ("i18n/p10/en.json", "i18n/p10/vi.json"),
    ("i18n/p11/en.json", "i18n/p11/vi.json"),
    ("i18n/r10/en.json", "i18n/r10/vi.json"),
    ("i18n/p4/en.json", "i18n/p4/vi.json"),
    ("i18n/p5/en.json", "i18n/p5/vi.json"),
    ("i18n/g5/en.json", "i18n/g5/vi.json"),
    ("i18n/w2/en.json", "i18n/w2/vi.json"),
    ("i18n/w5/en.json", "i18n/w5/vi.json"),
    ("i18n/w6/en.json", "i18n/w6/vi.json"),
    ("i18n/w7/en.json", "i18n/w7/vi.json"),
    ("i18n/w9/en.json", "i18n/w9/vi.json"),
    ("i18n/w8/en.json", "i18n/w8/vi.json"),
    ("i18n/w11/en.json", "i18n/w11/vi.json"),
    ("i18n/w10/en.json", "i18n/w10/vi.json"),
    ("i18n/s3/en.json", "i18n/s3/vi.json"),
    ("i18n/s5/en.json", "i18n/s5/vi.json"),
    ("i18n/w1p/en.json", "i18n/w1p/vi.json"),
    ("i18n/dr/en.json", "i18n/dr/vi.json"),
    ("i18n/x1/en.json", "i18n/x1/vi.json"),
    ("i18n/x2/en.json", "i18n/x2/vi.json"),
    ("i18n/x3/en.json", "i18n/x3/vi.json"),
    ("i18n/x4/en.json", "i18n/x4/vi.json"),
    ("i18n/x5/en.json", "i18n/x5/vi.json"),
    ("i18n/x6/en.json", "i18n/x6/vi.json"),
    ("i18n/x7/en.json", "i18n/x7/vi.json"),
    ("i18n/k1/en.json", "i18n/k1/vi.json"),
];

pub struct I18n {
    catalog: Catalog,
    locale: Locale,
}

impl Global for I18n {}

impl I18n {
    pub fn new(locale: Locale) -> I18n {
        let catalog = Catalog::from_json(&EN, &VI).unwrap_or_default();
        I18n { catalog, locale }
    }

    pub fn locale(&self) -> Locale {
        self.locale
    }

    pub fn text(&self, key: &str, args: &Args) -> String {
        self.catalog.t(self.locale, key, args)
    }
}

pub fn os_name() -> &'static str {
    if cfg!(target_os = "macos") { "Mac" } else { "PC" }
}

pub fn locale_from_env() -> Locale {
    let lang = std::env::var("ORRERY_LOCALE").or_else(|_| std::env::var("LANG")).unwrap_or_default();
    if lang.starts_with("vi") { Locale::Vi } else { Locale::En }
}

pub fn t(cx: &App, key: &str) -> SharedString {
    cx.global::<I18n>().text(key, &Args::new()).into()
}

pub fn t_args(cx: &App, key: &str, args: &[(&str, String)]) -> SharedString {
    let a = args.iter().fold(Args::new(), |a, (k, v)| a.set(k, v));
    cx.global::<I18n>().text(key, &a).into()
}

pub fn base_args(cx: &App, key: &str, args: &[(&str, String)]) -> SharedString {
    static BASE: std::sync::OnceLock<Catalog> = std::sync::OnceLock::new();
    let a = args.iter().fold(Args::new(), |a, (k, v)| a.set(k, v));
    BASE.get_or_init(Catalog::load).t(cx.global::<I18n>().locale(), key, &a).into()
}

pub fn set_locale(locale: Locale, cx: &mut App) {
    cx.set_global(I18n::new(locale));
    cx.refresh_windows();
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Map, Value};

    fn keys(src: &str) -> Vec<String> {
        let map: Map<String, Value> = serde_json::from_str(src).expect("json");
        let mut k: Vec<String> = map.keys().cloned().collect();
        k.sort();
        k
    }

    #[test]
    fn catalogs_parse_and_match() {
        if let Err(e) = Catalog::from_json(&EN, &VI) {
            panic!("{e}");
        }
        let mut all = Vec::new();
        for (en, vi) in EN.iter().zip(VI.iter()) {
            assert_eq!(keys(en), keys(vi));
            all.extend(keys(en));
        }
        let n = all.len();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), n, "duplicate i18n key across files");
    }

    #[test]
    fn args_render_in_both_locales() {
        let en = I18n::new(Locale::En);
        let vi = I18n::new(Locale::Vi);
        let a = Args::new().set("count", 3);
        let (plural_key, waiting_key) = ("sbar.terminals", "status.waiting");
        assert_eq!(en.text(plural_key, &a), "3 terminals");
        assert_eq!(vi.text(plural_key, &a), "3 terminal");
        assert_eq!(vi.text(waiting_key, &Args::new()), "Cần bạn");
    }

    #[test]
    fn source_has_no_quoted_ui_literals_for_status() {
        let en = I18n::new(Locale::En);
        for k in ["status.working", "status.waiting", "status.idle", "status.done", "status.error", "status.stale", "status.unknown"] {
            assert_ne!(en.text(k, &Args::new()), k);
        }
    }
}
