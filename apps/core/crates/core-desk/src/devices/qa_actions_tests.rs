use super::qa_actions::*;

#[test]
fn clear_needs_a_success_line() {
    assert!(clear_ok("Success\n"));
    assert!(clear_ok("  Success\r\n"));
    assert!(!clear_ok("Failed\n"));
    assert!(!clear_ok("java.lang.SecurityException: PID 1 does not have permission"));
    assert!(!clear_ok(""));
}

#[test]
fn uninstall_treats_a_missing_app_as_fine() {
    assert_eq!(uninstall_outcome("Success\n"), Removed::Done);
    assert_eq!(uninstall_outcome("Failure [DELETE_FAILED_INTERNAL_ERROR]"), Removed::Absent);
    assert_eq!(uninstall_outcome("Exception occurred while executing 'uninstall':\njava.lang.IllegalArgumentException: Unknown package: com.ex"), Removed::Absent);
    assert_eq!(uninstall_outcome("Failure [not installed for 0]"), Removed::Absent);
    assert_eq!(uninstall_outcome("Failure [DELETE_FAILED_DEVICE_POLICY_MANAGER]"), Removed::Failed);
    assert_eq!(uninstall_outcome("error: device offline"), Removed::Failed);
}

#[test]
fn launch_component_is_taken_from_the_last_line_only_for_the_package() {
    assert_eq!(launch_component("priority=0 preferredOrder=0\ncom.ex/.MainActivity\n", "com.ex"), Some("com.ex/.MainActivity".into()));
    assert_eq!(launch_component("com.ex/com.ex.ui.Home$Alias", "com.ex"), Some("com.ex/com.ex.ui.Home$Alias".into()));
    assert_eq!(launch_component("No activity found", "com.ex"), None);
    assert_eq!(launch_component("com.other/.Main", "com.ex"), None);
    assert_eq!(launch_component("com.ex/.Main;reboot", "com.ex"), None);
    assert_eq!(launch_component("com.ex/", "com.ex"), None);
}
