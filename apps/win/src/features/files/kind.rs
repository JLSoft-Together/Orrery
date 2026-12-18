use crate::ui::icons::Icon;

pub fn file_icon(name: &str) -> Icon {
    Icon::for_file(name)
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
