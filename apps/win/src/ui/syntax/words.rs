use super::Lang;

#[derive(Clone, Copy)]
pub(super) struct Rules {
    pub single: bool,
    pub template: bool,
    pub triple: bool,
    pub at_attr: bool,
    pub hash_attr: bool,
    pub bracket_attr: bool,
    pub macros: bool,
    pub char_lit: bool,
}

const BASE: Rules = Rules { single: false, template: false, triple: false, at_attr: false, hash_attr: false, bracket_attr: false, macros: false, char_lit: false };

pub(super) fn rules(lang: Lang) -> Option<Rules> {
    Some(match lang {
        Lang::Swift => Rules { triple: true, at_attr: true, hash_attr: true, ..BASE },
        Lang::Kotlin => Rules { single: true, triple: true, at_attr: true, ..BASE },
        Lang::Rust => Rules { hash_attr: true, bracket_attr: true, macros: true, char_lit: true, ..BASE },
        Lang::TypeScript | Lang::JavaScript => Rules { single: true, template: true, at_attr: true, ..BASE },
        _ => return None,
    })
}

pub(super) fn is_keyword(lang: Lang, w: &str) -> bool {
    match lang {
        Lang::Swift => swift(w),
        Lang::Kotlin => kotlin(w),
        Lang::Rust => rust(w),
        Lang::TypeScript => js(w) || ts_extra(w),
        Lang::JavaScript => js(w),
        _ => false,
    }
}

fn swift(w: &str) -> bool {
    matches!(
        w,
        "actor"
            | "any"
            | "as"
            | "associatedtype"
            | "async"
            | "await"
            | "break"
            | "case"
            | "catch"
            | "class"
            | "continue"
            | "default"
            | "defer"
            | "deinit"
            | "do"
            | "else"
            | "enum"
            | "extension"
            | "fallthrough"
            | "false"
            | "fileprivate"
            | "final"
            | "for"
            | "func"
            | "guard"
            | "if"
            | "import"
            | "in"
            | "init"
            | "inout"
            | "internal"
            | "is"
            | "let"
            | "mutating"
            | "nil"
            | "nonisolated"
            | "open"
            | "operator"
            | "override"
            | "private"
            | "protocol"
            | "public"
            | "repeat"
            | "rethrows"
            | "return"
            | "self"
            | "Self"
            | "some"
            | "static"
            | "struct"
            | "subscript"
            | "super"
            | "switch"
            | "throw"
            | "throws"
            | "true"
            | "try"
            | "typealias"
            | "var"
            | "weak"
            | "where"
            | "while"
            | "lazy"
            | "unowned"
    )
}

fn kotlin(w: &str) -> bool {
    matches!(
        w,
        "abstract"
            | "as"
            | "break"
            | "by"
            | "catch"
            | "class"
            | "companion"
            | "const"
            | "continue"
            | "data"
            | "do"
            | "else"
            | "enum"
            | "false"
            | "final"
            | "finally"
            | "for"
            | "fun"
            | "if"
            | "import"
            | "in"
            | "init"
            | "inline"
            | "interface"
            | "internal"
            | "is"
            | "lateinit"
            | "null"
            | "object"
            | "open"
            | "operator"
            | "override"
            | "package"
            | "private"
            | "protected"
            | "public"
            | "reified"
            | "return"
            | "sealed"
            | "super"
            | "suspend"
            | "this"
            | "throw"
            | "true"
            | "try"
            | "typealias"
            | "val"
            | "var"
            | "vararg"
            | "when"
            | "where"
            | "while"
    )
}

fn rust(w: &str) -> bool {
    matches!(
        w,
        "as" | "async"
            | "await"
            | "break"
            | "const"
            | "continue"
            | "crate"
            | "dyn"
            | "else"
            | "enum"
            | "extern"
            | "false"
            | "fn"
            | "for"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "pub"
            | "ref"
            | "return"
            | "self"
            | "Self"
            | "static"
            | "struct"
            | "super"
            | "trait"
            | "true"
            | "type"
            | "unsafe"
            | "use"
            | "where"
            | "while"
    )
}

fn js(w: &str) -> bool {
    matches!(
        w,
        "async"
            | "await"
            | "break"
            | "case"
            | "catch"
            | "class"
            | "const"
            | "continue"
            | "debugger"
            | "default"
            | "delete"
            | "do"
            | "else"
            | "export"
            | "extends"
            | "false"
            | "finally"
            | "for"
            | "from"
            | "function"
            | "if"
            | "import"
            | "in"
            | "instanceof"
            | "let"
            | "new"
            | "null"
            | "of"
            | "return"
            | "static"
            | "super"
            | "switch"
            | "this"
            | "throw"
            | "true"
            | "try"
            | "typeof"
            | "undefined"
            | "var"
            | "void"
            | "while"
            | "yield"
    )
}

fn ts_extra(w: &str) -> bool {
    matches!(
        w,
        "abstract"
            | "any"
            | "as"
            | "boolean"
            | "declare"
            | "enum"
            | "implements"
            | "interface"
            | "keyof"
            | "namespace"
            | "never"
            | "number"
            | "private"
            | "protected"
            | "public"
            | "readonly"
            | "satisfies"
            | "string"
            | "type"
            | "unknown"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyword_lists() {
        assert!(is_keyword(Lang::Rust, "fn"));
        assert!(is_keyword(Lang::Rust, "Self"));
        assert!(!is_keyword(Lang::Rust, "val"));
        assert!(is_keyword(Lang::Kotlin, "val"));
        assert!(is_keyword(Lang::Swift, "guard"));
        assert!(is_keyword(Lang::TypeScript, "interface"));
        assert!(!is_keyword(Lang::JavaScript, "interface"));
        assert!(is_keyword(Lang::JavaScript, "function"));
        assert!(!is_keyword(Lang::Json, "fn"));
    }

    #[test]
    fn rules_only_for_code_langs() {
        assert!(rules(Lang::Rust).is_some_and(|r| r.char_lit && r.macros));
        assert!(rules(Lang::TypeScript).is_some_and(|r| r.template && r.single));
        assert!(rules(Lang::Swift).is_some_and(|r| r.triple && !r.single));
        assert!(rules(Lang::Json).is_none());
        assert!(rules(Lang::Toml).is_none());
    }
}
