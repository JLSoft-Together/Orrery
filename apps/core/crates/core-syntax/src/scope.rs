#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scope {
    Keyword,
    String,
    Number,
    Comment,
    Type,
    Func,
    Var,
    Punct,
}

impl Scope {
    pub const ALL: [Scope; 8] = [
        Scope::Keyword,
        Scope::String,
        Scope::Number,
        Scope::Comment,
        Scope::Type,
        Scope::Func,
        Scope::Var,
        Scope::Punct,
    ];

    pub fn token(self) -> &'static str {
        match self {
            Scope::Keyword => "syn-keyword",
            Scope::String => "syn-string",
            Scope::Number => "syn-number",
            Scope::Comment => "syn-comment",
            Scope::Type => "syn-type",
            Scope::Func => "syn-func",
            Scope::Var => "syn-var",
            Scope::Punct => "well-ink",
        }
    }
}

pub fn scope_of(capture: &str) -> Option<Scope> {
    let head = capture.split('.').next().unwrap_or(capture);
    if head.starts_with('_') {
        return None;
    }
    let s = match head {
        "comment" => Scope::Comment,
        "string" | "escape" | "character" => Scope::String,
        "number" | "boolean" | "constant" | "float" => Scope::Number,
        "keyword" | "operator" | "tag" | "conditional" | "repeat" | "include" | "storage" => Scope::Keyword,
        "type" | "constructor" | "namespace" | "module" | "attribute" | "class" | "label" => Scope::Type,
        "function" | "method" | "macro" => Scope::Func,
        "variable" | "property" | "parameter" | "field" => Scope::Var,
        "punctuation" | "delimiter" | "bracket" => Scope::Punct,
        "text" | "markup" => return markup_scope(capture),
        _ => return None,
    };
    Some(s)
}

fn markup_scope(capture: &str) -> Option<Scope> {
    let rest = capture.split_once('.').map_or("", |(_, r)| r);
    match rest.split('.').next().unwrap_or("") {
        "title" | "heading" | "strong" | "emphasis" | "italic" | "bold" => Some(Scope::Keyword),
        "literal" | "raw" | "quote" => Some(Scope::String),
        "uri" | "reference" | "link" | "underline" => Some(Scope::Type),
        "list" => Some(Scope::Punct),
        _ => None,
    }
}
