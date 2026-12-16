use std::env;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=ORRERY_CHANNEL");
    println!("cargo:rustc-check-cfg=cfg(orrery_release_channel)");
    if env::var("ORRERY_CHANNEL").is_ok_and(|v| v == "preview" || v == "stable") {
        println!("cargo:rustc-cfg=orrery_release_channel");
    }
}
