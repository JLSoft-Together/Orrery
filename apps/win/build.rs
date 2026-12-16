use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0" xmlns:asmv3="urn:schemas-microsoft-com:asm.v3">
  <assemblyIdentity type="win32" name="Orrery.Win" version="VERSION4" processorArchitecture="*"/>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
  <asmv3:application>
    <asmv3:windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </asmv3:windowsSettings>
  </asmv3:application>
</assembly>
"#;

fn rc_path(p: &Path) -> String {
    p.display().to_string().replace('\\', "\\\\")
}

fn version_parts() -> [u16; 4] {
    let part = |k: &str| env::var(k).ok().and_then(|v| v.parse::<u16>().ok()).unwrap_or(0);
    [part("CARGO_PKG_VERSION_MAJOR"), part("CARGO_PKG_VERSION_MINOR"), part("CARGO_PKG_VERSION_PATCH"), 0]
}

fn rc_source(icon: &Path, manifest: Option<&Path>) -> String {
    let [a, b, c, d] = version_parts();
    let version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".into());
    let manifest = manifest.map(|m| format!("1 24 \"{}\"\n", rc_path(m))).unwrap_or_default();
    format!(
        r#"#pragma code_page(65001)
1 ICON "{icon}"
{manifest}1 VERSIONINFO
FILEVERSION {a},{b},{c},{d}
PRODUCTVERSION {a},{b},{c},{d}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "Orrery"
      VALUE "FileDescription", "Orrery"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "orrery-win"
      VALUE "OriginalFilename", "orrery-win.exe"
      VALUE "ProductName", "Orrery"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#,
        icon = rc_path(icon),
    )
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-env-changed=ORRERY_WIN_MANIFEST");
    println!("cargo:rerun-if-env-changed=ORRERY_CHANNEL");
    println!("cargo:rustc-check-cfg=cfg(orrery_release_channel)");
    if env::var("ORRERY_CHANNEL").is_ok_and(|v| v == "preview" || v == "stable") {
        println!("cargo:rustc-cfg=orrery_release_channel");
    }
    let target_windows = env::var("CARGO_CFG_TARGET_OS").is_ok_and(|v| v == "windows");
    let host_windows = env::var("HOST").is_ok_and(|v| v.contains("windows"));
    if !(target_windows && host_windows) {
        return;
    }
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let icon = root.join("assets").join("app.ico");
    let [a, b, c, d] = version_parts();
    let manifest = out.join("orrery-win.manifest");
    fs::write(&manifest, MANIFEST.replace("VERSION4", &format!("{a}.{b}.{c}.{d}"))).expect("write manifest");
    let own_manifest = env::var("ORRERY_WIN_MANIFEST").is_ok_and(|v| v == "1");
    let rc = out.join("orrery-win.rc");
    fs::write(&rc, rc_source(&icon, own_manifest.then_some(manifest.as_path()))).expect("write rc");
    if let Err(e) = embed_resource::compile(&rc, embed_resource::NONE).manifest_optional() {
        panic!("embed resources: {e}");
    }
}
