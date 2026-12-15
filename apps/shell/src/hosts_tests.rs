use super::*;

#[test]
fn the_local_snapshot_reads_only_ccm_keys() {
    assert!(LOCAL_SNAPSHOT_JS.contains("k.startsWith('ccm.')"));
}

#[test]
fn the_silent_installer_flags_are_the_ones_the_hooks_read() {
    assert_eq!(host_core::update::nsis_args(), ["/S", "--updated", "--force-run"]);
    let hooks = include_str!("../nsis/hooks.nsh");
    assert!(hooks.contains("--force-run"));
    assert!(hooks.contains("ExecWait '\"$R5\" /S"));
    assert!(hooks.contains("${If} $R2 == \"0\""));
}

#[test]
fn a_telegram_ask_carries_an_expiry_the_shim_checks() {
    let shim = include_str!("shim.js");
    assert!(shim.contains(r#"Date.now()>r.expires)return reply({ok:false,error:"noReply"})"#));
}

#[test]
fn a_reloaded_page_answers_a_telegram_ask_it_already_ran_instead_of_running_it_again() {
    let shim = include_str!("shim.js");
    assert!(shim.contains(r#"const RAN_KEY="ccm.orreryRan""#));
    assert!(shim.contains(r#"if(prev)return reply("r"in prev?prev.r:{ok:false,error:"dup"})"#));
    assert!(shim.contains(".then(done,()=>done({ok:false,error:\"failed\"}))"));
}

