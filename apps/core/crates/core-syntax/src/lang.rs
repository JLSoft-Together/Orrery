use std::sync::{Arc, OnceLock};
use tree_sitter::{Language, Query};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    Rust,
    JavaScript,
    TypeScript,
    Tsx,
    Python,
    Json,
    Html,
    Css,
    Bash,
    Go,
    Java,
    C,
    Cpp,
    Yaml,
    Toml,
    Markdown,
    Xml,
}

pub const SUPPORTED: [Lang; 17] = [
    Lang::Rust,
    Lang::JavaScript,
    Lang::TypeScript,
    Lang::Tsx,
    Lang::Python,
    Lang::Json,
    Lang::Html,
    Lang::Css,
    Lang::Bash,
    Lang::Go,
    Lang::Java,
    Lang::C,
    Lang::Cpp,
    Lang::Yaml,
    Lang::Toml,
    Lang::Markdown,
    Lang::Xml,
];

impl Lang {
    pub fn from_name(name: &str) -> Option<Lang> {
        let key = name.trim().trim_start_matches('.').to_ascii_lowercase();
        let l = match key.as_str() {
            "rs" | "rust" => Lang::Rust,
            "js" | "mjs" | "cjs" | "jsx" | "javascript" => Lang::JavaScript,
            "ts" | "mts" | "cts" | "typescript" => Lang::TypeScript,
            "tsx" => Lang::Tsx,
            "py" | "pyw" | "python" => Lang::Python,
            "json" | "jsonc" | "json5" | "map" | "webmanifest" => Lang::Json,
            "html" | "htm" => Lang::Html,
            "css" => Lang::Css,
            "sh" | "bash" | "zsh" | "shellscript" | "shell" => Lang::Bash,
            "go" => Lang::Go,
            "java" => Lang::Java,
            "c" | "h" => Lang::C,
            "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" => Lang::Cpp,
            "yml" | "yaml" => Lang::Yaml,
            "toml" => Lang::Toml,
            "md" | "mdx" | "markdown" => Lang::Markdown,
            "xml" | "svg" | "plist" | "xsd" | "xsl" | "xaml" => Lang::Xml,
            _ => return None,
        };
        Some(l)
    }

    pub fn id(self) -> &'static str {
        match self {
            Lang::Rust => "rust",
            Lang::JavaScript => "javascript",
            Lang::TypeScript => "typescript",
            Lang::Tsx => "tsx",
            Lang::Python => "python",
            Lang::Json => "json",
            Lang::Html => "html",
            Lang::Css => "css",
            Lang::Bash => "bash",
            Lang::Go => "go",
            Lang::Java => "java",
            Lang::C => "c",
            Lang::Cpp => "cpp",
            Lang::Yaml => "yaml",
            Lang::Toml => "toml",
            Lang::Markdown => "markdown",
            Lang::Xml => "xml",
        }
    }

    pub(crate) fn language(self) -> Language {
        match self {
            Lang::Rust => tree_sitter_rust::LANGUAGE.into(),
            Lang::JavaScript => tree_sitter_javascript::LANGUAGE.into(),
            Lang::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            Lang::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
            Lang::Python => tree_sitter_python::LANGUAGE.into(),
            Lang::Json => tree_sitter_json::LANGUAGE.into(),
            Lang::Html => tree_sitter_html::LANGUAGE.into(),
            Lang::Css => tree_sitter_css::LANGUAGE.into(),
            Lang::Bash => tree_sitter_bash::LANGUAGE.into(),
            Lang::Go => tree_sitter_go::LANGUAGE.into(),
            Lang::Java => tree_sitter_java::LANGUAGE.into(),
            Lang::C => tree_sitter_c::LANGUAGE.into(),
            Lang::Cpp => tree_sitter_cpp::LANGUAGE.into(),
            Lang::Yaml => tree_sitter_yaml::LANGUAGE.into(),
            Lang::Toml => tree_sitter_toml_ng::LANGUAGE.into(),
            Lang::Markdown => tree_sitter_md::LANGUAGE.into(),
            Lang::Xml => tree_sitter_xml::LANGUAGE_XML.into(),
        }
    }

    fn query_source(self) -> String {
        let js = || {
            format!(
                "{}\n{}",
                tree_sitter_javascript::HIGHLIGHT_QUERY,
                tree_sitter_javascript::JSX_HIGHLIGHT_QUERY
            )
        };
        match self {
            Lang::Rust => tree_sitter_rust::HIGHLIGHTS_QUERY.into(),
            Lang::JavaScript => js(),
            Lang::TypeScript => format!(
                "{}\n{}",
                tree_sitter_javascript::HIGHLIGHT_QUERY,
                tree_sitter_typescript::HIGHLIGHTS_QUERY
            ),
            Lang::Tsx => format!("{}\n{}", js(), tree_sitter_typescript::HIGHLIGHTS_QUERY),
            Lang::Python => tree_sitter_python::HIGHLIGHTS_QUERY.into(),
            Lang::Json => tree_sitter_json::HIGHLIGHTS_QUERY.into(),
            Lang::Html => tree_sitter_html::HIGHLIGHTS_QUERY.into(),
            Lang::Css => tree_sitter_css::HIGHLIGHTS_QUERY.into(),
            Lang::Bash => tree_sitter_bash::HIGHLIGHT_QUERY.into(),
            Lang::Go => tree_sitter_go::HIGHLIGHTS_QUERY.into(),
            Lang::Java => tree_sitter_java::HIGHLIGHTS_QUERY.into(),
            Lang::C => tree_sitter_c::HIGHLIGHT_QUERY.into(),
            Lang::Cpp => format!(
                "{}\n{}",
                tree_sitter_c::HIGHLIGHT_QUERY,
                tree_sitter_cpp::HIGHLIGHT_QUERY
            ),
            Lang::Yaml => tree_sitter_yaml::HIGHLIGHTS_QUERY.into(),
            Lang::Toml => tree_sitter_toml_ng::HIGHLIGHTS_QUERY.into(),
            Lang::Markdown => tree_sitter_md::HIGHLIGHT_QUERY_BLOCK.into(),
            Lang::Xml => tree_sitter_xml::XML_HIGHLIGHT_QUERY.into(),
        }
    }

    pub(crate) fn query(self) -> Option<Arc<Query>> {
        static CACHE: [OnceLock<Option<Arc<Query>>>; 17] = [const { OnceLock::new() }; 17];
        let idx = SUPPORTED.iter().position(|l| *l == self)?;
        CACHE[idx]
            .get_or_init(|| {
                Query::new(&self.language(), &self.query_source())
                    .ok()
                    .map(Arc::new)
            })
            .clone()
    }
}
