use ui_base::i18n::plural::select;
use ui_base::i18n::{Args, Message, Part};

fn r(src: &str, args: &Args) -> String {
    Message::parse(src).unwrap().render(args)
}

#[test]
fn i18n_text_and_args() {
    let m = Message::parse("Hello {name}, {n} items").unwrap();
    assert_eq!(m.arg_names(), vec!["n", "name"]);
    assert_eq!(m.forms.len(), 1);
    assert_eq!(m.forms[0][0], Part::Text("Hello ".into()));
    assert_eq!(r("Hello {name}!", &Args::new().set("name", "Jin")), "Hello Jin!");
}

#[test]
fn i18n_missing_arg_renders_empty() {
    assert_eq!(r("a{x}b", &Args::new()), "ab");
}

#[test]
fn i18n_literals() {
    assert_eq!(r("{'@'}{bot} go", &Args::new().set("bot", "x")), "@x go");
    assert_eq!(r("a {'|'} b", &Args::new()), "a | b");
    assert_eq!(r("Leave. {'{owner}'} is you.", &Args::new()), "Leave. {owner} is you.");
}

#[test]
fn i18n_plural_forms_two() {
    let src = "{n} line | {n} lines";
    assert_eq!(r(src, &Args::new().plural(0)), "0 lines");
    assert_eq!(r(src, &Args::new().plural(1)), "1 line");
    assert_eq!(r(src, &Args::new().plural(2)), "2 lines");
    assert_eq!(r(src, &Args::new().plural(5)), "5 lines");
    assert_eq!(r(src, &Args::new().set("n", 9)), "9 line");
}

#[test]
fn i18n_plural_forms_three() {
    let src = "No file | 1 file | {n} files";
    assert_eq!(r(src, &Args::new().plural(0)), "No file");
    assert_eq!(r(src, &Args::new().plural(1)), "1 file");
    assert_eq!(r(src, &Args::new().plural(2)), "2 files");
    assert_eq!(r(src, &Args::new().plural(5)), "5 files");
}

#[test]
fn i18n_plural_select_table() {
    assert_eq!((select(2, None), select(2, Some(0)), select(2, Some(1)), select(2, Some(7))), (0, 1, 0, 1));
    assert_eq!((select(3, Some(0)), select(3, Some(1)), select(3, Some(2)), select(3, Some(9))), (0, 1, 2, 2));
    assert_eq!(select(1, Some(5)), 0);
    assert_eq!(select(2, Some(-1)), 0);
}

#[test]
fn i18n_rejects_unsupported_syntax() {
    for bad in ["a @:b.c", "{", "{a b}", "{'x}", "a } b", "{0}", "{}", "x @ y"] {
        assert!(Message::parse(bad).is_err(), "{bad} should fail");
    }
}

#[test]
fn i18n_macros_use_global_catalog() {
    use ui_base::i18n::global;
    use ui_base::i18n::Locale;
    global::set_locale(Locale::En);
    assert_eq!(ui_base::tn!("ctxSources.lines", 1), "1 line");
    assert_eq!(ui_base::tn!("ctxSources.lines", 3), "3 lines");
    assert_eq!(ui_base::t!("does.not.exist"), "does.not.exist");
    assert!(global::take_missing().contains(&"does.not.exist".to_string()));
    global::set_locale(Locale::Vi);
    assert_eq!(global::locale(), Locale::Vi);
}
