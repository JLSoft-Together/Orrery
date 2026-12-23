use orrery_win::vm::launch::shell_label;

#[test]
fn a_windows_pane_is_always_powershell_whatever_shell_is_set() {
    assert_eq!(shell_label(Some("C:\\Program Files\\Git\\bin\\bash.exe"), true), "powershell");
    assert_eq!(shell_label(Some("/bin/bash.exe"), true), "powershell");
    assert_eq!(shell_label(None, true), "powershell");
}

#[test]
fn a_posix_pane_is_named_after_the_login_shell() {
    assert_eq!(shell_label(Some("/bin/zsh"), false), "zsh");
    assert_eq!(shell_label(Some(""), false), "sh");
    assert_eq!(shell_label(None, false), "sh");
}
