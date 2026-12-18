use crate::ui::icons::Icon;

const CODE: &[&str] = &["rs", "ts", "tsx", "js", "jsx", "mjs", "cjs", "py", "go", "java", "kt", "kts", "swift", "c", "h", "cpp", "hpp", "cs", "rb", "php", "lua", "sh", "ps1", "bat", "html", "css", "scss", "vue", "svelte", "sql", "dart"];
const DATA: &[&str] = &["json", "jsonc", "yaml", "yml", "toml", "xml", "ini", "lock", "env", "csv", "plist"];
const TEXT: &[&str] = &["md", "mdx", "txt", "log", "rst", "pdf", "doc", "docx"];
const IMAGE: &[&str] = &["png", "jpg", "jpeg", "gif", "webp", "svg", "ico", "bmp", "avif"];

pub fn file_icon(name: &str) -> Icon {
    let lower = name.to_ascii_lowercase();
    let ext = lower.rsplit_once('.').map_or("", |(_, e)| e);
    if lower.starts_with('.') && !lower[1..].contains('.') {
        return Icon::FileData;
    }
    for (set, icon) in [(CODE, Icon::FileCode), (DATA, Icon::FileData), (TEXT, Icon::FileText), (IMAGE, Icon::FileImage)] {
        if set.contains(&ext) {
            return icon;
        }
    }
    match lower.as_str() {
        "makefile" | "dockerfile" => Icon::FileCode,
        "license" | "readme" | "changelog" => Icon::FileText,
        _ => Icon::File,
    }
}

pub fn folder_icon(expanded: bool) -> Icon {
    if expanded { Icon::FolderOpen } else { Icon::Folder }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_picks_the_icon_case_insensitively() {
        assert_eq!(file_icon("main.RS"), Icon::FileCode);
        assert_eq!(file_icon("package.json"), Icon::FileData);
        assert_eq!(file_icon("README.md"), Icon::FileText);
        assert_eq!(file_icon("logo.png"), Icon::FileImage);
        assert_eq!(file_icon(".gitignore"), Icon::FileData);
        assert_eq!(file_icon("Makefile"), Icon::FileCode);
        assert_eq!(file_icon("archive.zip"), Icon::File);
        assert_eq!(file_icon("noext"), Icon::File);
    }
}
