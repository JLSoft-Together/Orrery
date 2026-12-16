use super::lang::{Lang, SUPPORTED};
use std::sync::{Arc, OnceLock};
use tree_sitter::{Language, Query};

const KOTLIN_QUERY: &str = include_str!("../queries/kotlin.scm");

fn scss_language() -> Language {
    tree_sitter_scss::language()
}

fn less_language() -> Language {
    tree_sitter_less::language()
}

impl Lang {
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
            Lang::Scss => scss_language(),
            Lang::Less => less_language(),
            Lang::Kotlin => tree_sitter_kotlin_ng::LANGUAGE.into(),
            Lang::Swift => tree_sitter_swift::LANGUAGE.into(),
            Lang::CSharp => tree_sitter_c_sharp::LANGUAGE.into(),
            Lang::Php => tree_sitter_php::LANGUAGE_PHP.into(),
            Lang::Ruby => tree_sitter_ruby::LANGUAGE.into(),
            Lang::Sql => tree_sitter_sequel::LANGUAGE.into(),
            Lang::Lua => tree_sitter_lua::LANGUAGE.into(),
            Lang::Dart => tree_sitter_dart::LANGUAGE.into(),
            Lang::PowerShell => tree_sitter_powershell::LANGUAGE.into(),
            Lang::Diff => tree_sitter_diff::LANGUAGE.into(),
            Lang::Ini => tree_sitter_ini::LANGUAGE.into(),
            Lang::Make => tree_sitter_make::LANGUAGE.into(),
            Lang::Bat => tree_sitter_batch::LANGUAGE.into(),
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
            Lang::Scss => format!("{}\n{}", tree_sitter_css::HIGHLIGHTS_QUERY, tree_sitter_scss::HIGHLIGHTS_QUERY),
            Lang::Less => format!("{}\n{}", tree_sitter_css::HIGHLIGHTS_QUERY, tree_sitter_less::HIGHLIGHTS_QUERY),
            Lang::Kotlin => KOTLIN_QUERY.into(),
            Lang::Swift => tree_sitter_swift::HIGHLIGHTS_QUERY.into(),
            Lang::CSharp => tree_sitter_c_sharp::HIGHLIGHTS_QUERY.into(),
            Lang::Php => tree_sitter_php::HIGHLIGHTS_QUERY.into(),
            Lang::Ruby => tree_sitter_ruby::HIGHLIGHTS_QUERY.into(),
            Lang::Sql => tree_sitter_sequel::HIGHLIGHTS_QUERY.into(),
            Lang::Lua => tree_sitter_lua::HIGHLIGHTS_QUERY.into(),
            Lang::Dart => tree_sitter_dart::HIGHLIGHTS_QUERY.into(),
            Lang::PowerShell => tree_sitter_powershell::HIGHLIGHTS_QUERY.into(),
            Lang::Diff => tree_sitter_diff::HIGHLIGHTS_QUERY.into(),
            Lang::Ini => tree_sitter_ini::HIGHLIGHTS_QUERY.into(),
            Lang::Make => tree_sitter_make::HIGHLIGHTS_QUERY.into(),
            Lang::Bat => tree_sitter_batch::HIGHLIGHTS_QUERY.into(),
        }
    }

    pub(crate) fn query(self) -> Option<Arc<Query>> {
        static CACHE: [OnceLock<Option<Arc<Query>>>; SUPPORTED.len()] =
            [const { OnceLock::new() }; SUPPORTED.len()];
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
