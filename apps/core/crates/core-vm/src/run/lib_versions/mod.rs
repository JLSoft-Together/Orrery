macro_rules! re {
    ($src:expr, $flags:expr) => {{
        static R: std::sync::OnceLock<crate::js_re::Re> = std::sync::OnceLock::new();
        R.get_or_init(|| crate::js_re::Re::new($src, $flags))
    }};
}

pub mod parse;
pub mod rows;
pub mod ver;

pub use parse::{depfile_kind, parse_dep_file, parse_gradle_deps, parse_package_json, parse_pubspec, parse_versions_toml, range_base, Dep, DepFileKind};
pub use rows::{fixed_all, lib_key, lib_page, lib_rows, osv_page, queries_of, row_vulns, sort_vulns, upgrade_prompt, vuln_map, vuln_queries_of, LibLookup, LibQuery, LibRow, LibStatus, LibVuln, LibVulnLookup, LibVulnQuery, VulnMap};
pub use ver::{bump_kind, compare_lib_versions, is_lib_name, is_lib_version, is_prerelease_version, parse_lib_version, vuln_rank, worst_severity, BumpKind, LibVersion, VulnSeverity};
