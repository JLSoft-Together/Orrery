use super::bundle::*;
use super::bundle_install::obb_remote;
use super::bundle_plan::{plan, Plan};
use super::bundle_select::{classify, Profile, Role};
use super::bundle_stage::{sweep, Quota, Staging, STALE};
use crate::layout::zip::tests::build_zip;
use crate::run::android::testutil::tmp_dir;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

fn phone() -> Profile {
    Profile { sdk: 34, abis: vec!["arm64-v8a".into(), "armeabi-v7a".into()], density: 450 }
}

fn file(name: &str, bytes: &[u8]) -> PathBuf {
    let path = PathBuf::from(tmp_dir("bundle")).join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

fn zip_of(names: &[&str]) -> Vec<u8> {
    build_zip(&names.iter().map(|n| (*n, b"x".as_slice(), false)).collect::<Vec<_>>())
}

fn planned(bytes: &[u8], profile: &Profile) -> Result<Plan, BundleError> {
    plan(&mut Archive::open(&file("a.apks", bytes), LIMITS)?, profile)
}

fn names(p: &Plan) -> Vec<&str> {
    p.parts.iter().map(|x| x.entry.as_str()).collect()
}

fn open_error(bytes: &[u8], limits: Limits) -> Option<BundleError> {
    Archive::open(&file("a.xapk", bytes), limits).err()
}

fn patch_central(mut zip: Vec<u8>, at: usize, value: &[u8]) -> Vec<u8> {
    let start = zip.windows(4).position(|w| w == 0x0201_4b50u32.to_le_bytes()).unwrap();
    zip[start + at..start + at + value.len()].copy_from_slice(value);
    zip
}

fn num(field: u64, value: u64) -> Vec<u8> {
    let mut out = varint(field << 3);
    out.extend(varint(value));
    out
}

fn msg(field: u64, body: &[u8]) -> Vec<u8> {
    let mut out = varint(field << 3 | 2);
    out.extend(varint(body.len() as u64));
    out.extend_from_slice(body);
    out
}

fn varint(mut v: u64) -> Vec<u8> {
    let mut out = Vec::new();
    while v >= 0x80 {
        out.push(v as u8 | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
    out
}

fn toc_apk(path: &str, targeting: &[u8], split: Option<(&str, bool)>, standalone: bool) -> Vec<u8> {
    let mut body = msg(1, targeting);
    body.extend(msg(2, path.as_bytes()));
    if let Some((id, master)) = split {
        let mut meta = msg(1, id.as_bytes());
        meta.extend(num(2, u64::from(master)));
        body.extend(msg(3, &meta));
    }
    if standalone {
        body.extend(msg(4, &[]));
    }
    msg(2, &body)
}

fn toc_variant(min_sdk: u64, apks: &[Vec<u8>]) -> Vec<u8> {
    let mut body = msg(1, &msg(1, &msg(1, &msg(1, &num(1, min_sdk)))));
    body.extend(msg(2, &apks.concat()));
    msg(1, &body)
}

fn asset_apk(path: &str, split: &str, targeting: &[u8]) -> Vec<u8> {
    let mut slice = msg(1, split.as_bytes());
    slice.extend(num(2, 1));
    let mut body = msg(1, targeting);
    body.extend(msg(2, path.as_bytes()));
    body.extend(msg(7, &slice));
    msg(2, &body)
}

fn asset_set(name: &str, delivery: u64, apks: &[Vec<u8>]) -> Vec<u8> {
    let mut meta = msg(1, name.as_bytes());
    meta.extend(num(4, delivery));
    let mut body = msg(1, &meta);
    body.extend(apks.concat());
    msg(3, &body)
}

fn abi(alias: u64) -> Vec<u8> {
    msg(1, &msg(1, &num(1, alias)))
}

#[test]
fn split_names_are_classified() {
    assert_eq!(classify("base.apk"), Role::Base);
    assert_eq!(classify("base-master.apk"), Role::Base);
    assert_eq!(classify("split_config.arm64_v8a.apk"), Role::Abi("arm64_v8a".into()));
    assert_eq!(classify("config.xxhdpi.apk"), Role::Density("xxhdpi".into()));
    assert_eq!(classify("split_config.vi.apk"), Role::Lang);
    assert_eq!(classify("camera.apk"), Role::Feature);
}

#[test]
fn picks_one_abi_and_the_nearest_density() {
    let zip = zip_of(&["base.apk", "split_config.armeabi_v7a.apk", "split_config.arm64_v8a.apk", "split_config.x86.apk", "split_config.hdpi.apk", "split_config.xxhdpi.apk", "split_config.vi.apk", "split_config.en.apk"]);
    let p = planned(&zip, &phone()).unwrap();
    assert_eq!(names(&p), ["base.apk", "split_config.arm64_v8a.apk", "split_config.xxhdpi.apk", "split_config.vi.apk", "split_config.en.apk"]);
    let old = planned(&zip, &Profile { sdk: 30, abis: vec!["armeabi-v7a".into()], density: 200 }).unwrap();
    assert_eq!(names(&old)[1..3], ["split_config.armeabi_v7a.apk", "split_config.hdpi.apk"]);
}

#[test]
fn a_bundle_without_a_fitting_split_is_refused() {
    let zip = zip_of(&["base.apk", "split_config.x86.apk"]);
    assert_eq!(planned(&zip, &phone()), Err(BundleError::Abi));
    assert_eq!(planned(&zip_of(&["split_config.arm64_v8a.apk"]), &phone()), Err(BundleError::NoSplit));
    assert_eq!(planned(&zip_of(&["readme.txt"]), &phone()), Err(BundleError::NoSplit));
}

#[test]
fn xapk_manifest_gives_roles_package_and_expansions() {
    let manifest = br#"{"package_name":"com.ex","split_apks":[{"file":"com.ex.apk","id":"base"},{"file":"config.arm64_v8a.apk","id":"config.arm64_v8a"}],"expansions":[{"file":"main.obb","install_path":"Android/obb/com.ex/main.1.com.ex.obb"}]}"#;
    let zip = build_zip(&[("manifest.json", manifest, true), ("com.ex.apk", b"a", false), ("config.arm64_v8a.apk", b"b", false), ("main.obb", b"o", false)]);
    let p = planned(&zip, &phone()).unwrap();
    assert_eq!(p.declared.as_deref(), Some("com.ex"));
    assert_eq!(names(&p), ["com.ex.apk", "config.arm64_v8a.apk"]);
    assert_eq!((p.expansions[0].entry.as_str(), p.expansions[0].target.as_str()), ("main.obb", "Android/obb/com.ex/main.1.com.ex.obb"));
    let missing = build_zip(&[("manifest.json", br#"{"split_apks":[{"file":"gone.apk","id":"base"}]}"#, false)]);
    assert_eq!(planned(&missing, &phone()), Err(BundleError::NoSplit));
    let data = build_zip(&[("manifest.json", b"{}", false), ("base.apk", b"a", false), ("Android/data/com.ex/x", b"d", false)]);
    assert_eq!(planned(&data, &phone()), Err(BundleError::Unsafe));
}

#[test]
fn bundletool_toc_chooses_the_variant_for_the_device() {
    let split = toc_variant(21, &[
        toc_apk("splits/base-master.apk", &[], Some(("", true)), false),
        toc_apk("splits/base-arm64_v8a.apk", &abi(3), Some(("config.arm64_v8a", false)), false),
        toc_apk("splits/base-x86.apk", &abi(4), Some(("config.x86", false)), false),
    ]);
    let alone = toc_variant(1, &[toc_apk("standalones/universal.apk", &[], None, true)]);
    let future = toc_variant(99, &[toc_apk("splits/next.apk", &[], Some(("", true)), false)]);
    let toc = [split, alone, future].concat();
    let zip = build_zip(&[("toc.pb", &toc, false), ("splits/base-master.apk", b"a", false), ("splits/base-arm64_v8a.apk", b"b", false), ("splits/base-x86.apk", b"c", false), ("standalones/universal.apk", b"u", false)]);
    assert_eq!(names(&planned(&zip, &phone()).unwrap()), ["splits/base-master.apk", "splits/base-arm64_v8a.apk"]);
    let ancient = Profile { sdk: 19, ..phone() };
    assert_eq!(names(&planned(&zip, &ancient).unwrap()), ["standalones/universal.apk"]);
    let gone = build_zip(&[("toc.pb", &toc, false)]);
    assert_eq!(planned(&gone, &phone()), Err(BundleError::NoSplit));
    assert_eq!(planned(&build_zip(&[("toc.pb", b"\xff\xff\xff", false)]), &phone()), Err(BundleError::Bad));
}

#[test]
fn damaged_archives_are_refused() {
    assert_eq!(open_error(b"not a zip", LIMITS), Some(BundleError::Bad));
    let mut cut = zip_of(&["base.apk"]);
    cut.truncate(cut.len() - 8);
    assert_eq!(open_error(&cut, LIMITS), Some(BundleError::Bad));
    assert_eq!(planned(&zip_of(&["AndroidManifest.xml"]), &phone()), Err(BundleError::Bad));
}

#[test]
fn hostile_archives_are_refused() {
    for name in ["../x.apk", "/etc/x.apk", "a/../../x.apk", "c:x.apk", "a\\x.apk", "a//x.apk"] {
        assert_eq!(open_error(&zip_of(&[name]), LIMITS), Some(BundleError::Unsafe), "{name}");
    }
    let link = patch_central(zip_of(&["base.apk"]), 38, &(0o120777u32 << 16).to_le_bytes());
    assert_eq!(open_error(&link, LIMITS), Some(BundleError::Unsafe));
    let locked = patch_central(zip_of(&["base.apk"]), 8, &1u16.to_le_bytes());
    assert_eq!(open_error(&locked, LIMITS), Some(BundleError::Encrypted));
    assert_eq!(open_error(&zip_of(&["a.apk", "a.apk"]), LIMITS), Some(BundleError::Unsafe));
    assert_eq!(open_error(&zip_of(&["a.apk", "b.apk"]), Limits { entries: 1, ..LIMITS }), Some(BundleError::TooLarge));
    assert_eq!(open_error(&zip_of(&["a.apk", "b.apk"]), Limits { total: 1, ..LIMITS }), Some(BundleError::TooLarge));
}

#[test]
fn an_entry_larger_than_declared_stops_extraction() {
    let zip = build_zip(&[("base.apk", &[7u8; 4096], true)]);
    let lying = patch_central(zip, 24, &10u32.to_le_bytes());
    let mut a = Archive::open(&file("a.xapk", &lying), LIMITS).unwrap();
    let dest = PathBuf::from(tmp_dir("lie")).join("out.apk");
    assert_eq!(a.extract("base.apk", &dest), Err(BundleError::Bad));
    assert!(std::fs::metadata(&dest).map(|m| m.len() <= 10).unwrap_or(true));
}

#[test]
fn staging_is_removed_with_its_content() {
    let base = PathBuf::from(tmp_dir("stage"));
    let staging = Staging::create(&base, 10).unwrap();
    let inner = staging.path().to_path_buf();
    std::fs::write(inner.join("split-0.apk"), b"x").unwrap();
    drop(staging);
    assert!(!inner.exists());
}

#[test]
fn staging_adds_up_every_byte_it_writes() {
    let zip = build_zip(&[("a.apk", b"123456", true), ("b.apk", b"123456", true)]);
    let mut a = Archive::open(&file("a.apks", &zip), LIMITS).unwrap();
    let mut staging = Staging::create(&PathBuf::from(tmp_dir("sum")), 10).unwrap();
    staging.take(&mut a, "a.apk", "0").unwrap();
    assert_eq!(staging.take(&mut a, "b.apk", "1"), Err(BundleError::TooLarge));
    assert_eq!(staging.take(&mut a, "a.apk", "2"), Err(BundleError::TooLarge));
}

#[test]
fn the_quota_checks_the_total_and_the_free_disk_space() {
    let quota = Quota { total: 100, free: Some(64 * 1024 * 1024 + 50) };
    assert_eq!(quota.admit(50), Ok(()));
    assert_eq!(quota.admit(51), Err(BundleError::DiskFull));
    assert_eq!(quota.admit(101), Err(BundleError::TooLarge));
    assert_eq!(Quota { total: 100, free: None }.admit(100), Ok(()));
}

#[test]
fn the_sweep_removes_only_stale_folders_of_orrery() {
    let base = PathBuf::from(tmp_dir("sweep"));
    let mine = base.join("orrery-bundle-0123456789abcdef");
    let others = ["orrery-bundle-xyz", "orrery-bundle-FEDCBA9876543210", "orrery-bundle-0123456789abcdef0", "keep-me"];
    for d in others.iter().map(|n| base.join(n)).chain([mine.clone()]) {
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("f"), b"x").unwrap();
    }
    let plain = base.join("orrery-bundle-1111111111111111");
    std::fs::write(&plain, b"x").unwrap();
    #[cfg(unix)]
    let link = {
        let link = base.join("orrery-bundle-2222222222222222");
        std::os::unix::fs::symlink(base.join("keep-me"), &link).unwrap();
        link
    };
    let later = SystemTime::now() + STALE + Duration::from_secs(60);
    assert_eq!(sweep(&base, SystemTime::now()), 0);
    assert_eq!(sweep(&base, later), 1);
    assert!(!mine.exists() && plain.exists());
    assert!(others.iter().all(|n| base.join(n).join("f").exists()));
    #[cfg(unix)]
    assert!(std::fs::symlink_metadata(link).is_ok());
}

#[test]
fn duplicate_expansions_and_toc_paths_are_refused() {
    let xapk = |expansions: &str| {
        let manifest = format!(r#"{{"split_apks":[{{"file":"base.apk","id":"base"}}],"expansions":[{expansions}]}}"#);
        planned(&build_zip(&[("manifest.json", manifest.as_bytes(), false), ("base.apk", b"a", false), ("a.obb", b"a", false), ("b.obb", b"b", false)]), &phone())
    };
    let one = |file: &str, target: &str| format!(r#"{{"file":"{file}","install_path":"Android/obb/com.ex/{target}"}}"#);
    assert_eq!(xapk(&[one("a.obb", "x.obb"), one("a.obb", "y.obb")].join(",")), Err(BundleError::Unsafe));
    assert_eq!(xapk(&[one("a.obb", "x.obb"), one("b.obb", "x.obb")].join(",")), Err(BundleError::Unsafe));
    assert!(xapk(&[one("a.obb", "x.obb"), one("b.obb", "y.obb")].join(",")).is_ok());
    let base = toc_apk("splits/base-master.apk", &[], Some(("", true)), false);
    let twice = toc_apk("splits/a.apk", &[], Some(("camera", true)), false);
    let toc = toc_variant(21, &[base, twice.clone(), twice]);
    let zip = build_zip(&[("toc.pb", &toc, false), ("splits/base-master.apk", b"a", false), ("splits/a.apk", b"b", false)]);
    assert_eq!(planned(&zip, &phone()), Err(BundleError::Bad));
}

#[test]
fn the_master_split_of_a_feature_module_is_not_a_second_base() {
    let toc = toc_variant(21, &[
        toc_apk("splits/base-master.apk", &[], Some(("", true)), false),
        toc_apk("splits/camera-master.apk", &[], Some(("camera", true)), false),
    ]);
    let zip = build_zip(&[("toc.pb", &toc, false), ("splits/base-master.apk", b"a", false), ("splits/camera-master.apk", b"b", false)]);
    let p = planned(&zip, &phone()).unwrap();
    assert_eq!(names(&p), ["splits/base-master.apk", "splits/camera-master.apk"]);
    assert_eq!(p.parts.iter().filter(|x| x.role == Role::Base).count(), 1);
}

#[test]
fn install_time_asset_packs_are_installed_and_later_ones_are_named() {
    let bundle = |sets: &[Vec<u8>]| {
        let mut toc = toc_variant(21, &[toc_apk("splits/base-master.apk", &[], Some(("", true)), false)]);
        toc.extend(sets.concat());
        planned(&build_zip(&[("toc.pb", &toc, false), ("splits/base-master.apk", b"a", false), ("asset-slices/maps-master.apk", b"m", false)]), &phone())
    };
    let maps = asset_set("maps", 1, &[asset_apk("asset-slices/maps-master.apk", "maps", &[])]);
    let later = asset_set("levels", 2, &[]);
    let lazy = asset_set("skins", 3, &[]);
    let p = bundle(&[maps.clone(), later, lazy]).unwrap();
    assert_eq!(names(&p), ["splits/base-master.apk", "asset-slices/maps-master.apk"]);
    assert_eq!(p.skipped, ["levels", "skins"]);
    let gone = asset_set("gone", 1, &[asset_apk("asset-slices/gone.apk", "gone", &[])]);
    assert_eq!(bundle(&[gone]), Err(BundleError::NoSplit));
    for broken in [asset_set("x", 0, &[]), asset_set("x", 1, &[]), asset_set("x", 1, &[msg(2, b"\xff\xff")]), msg(3, b"\xff\xff"), asset_set("x", 1, &[asset_apk("asset-slices/maps-master.apk", "x", &msg(6, &[]))])] {
        assert_eq!(bundle(&[maps.clone(), broken]), Err(BundleError::Assets));
    }
}

#[test]
fn a_manifest_that_repeats_one_long_string_is_refused() {
    let count = 2000u32;
    let text = vec![b'a'; 4000];
    let words = |v: &[u32]| v.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>();
    let mut data = vec![0x8f, 0xa0, 0x8f, 0xa0];
    data.extend(&text);
    data.push(0);
    data.resize(data.len().div_ceil(4) * 4, 0);
    let start = 28 + count * 4;
    let mut pool = words(&[0x001c_0001, start + data.len() as u32, count, 0, 0x100, start, 0]);
    pool.extend(words(&vec![0; count as usize]));
    pool.extend(data);
    let mut xml = words(&[0x0008_0003, 8 + pool.len() as u32 + 8]);
    xml.extend(&pool);
    xml.extend(words(&[0x0008_0100, 8]));
    assert!(crate::apk::axml::parse_axml(&xml).is_none());
}

#[test]
fn obb_targets_stay_inside_the_package_folder() {
    assert_eq!(obb_remote("Android/obb/com.ex/main.1.com.ex.obb", "com.ex"), Some("/sdcard/Android/obb/com.ex/main.1.com.ex.obb".into()));
    for bad in ["Android/obb/com.other/main.obb", "Android/obb/com.exx/main.obb", "Android/obb/com.ex/a/b.obb", "Android/obb/com.ex/../x.obb", "Android/obb/com.ex/x;rm.obb", "Android/obb/com.ex/.obb", "Android/data/com.ex/main.obb", "Android/obb/com.ex/main.apk", "/sdcard/Android/obb/com.ex/main.obb"] {
        assert_eq!(obb_remote(bad, "com.ex"), None, "{bad}");
    }
}

#[test]
fn recognises_bundle_names() {
    assert!(is_bundle_name("/a/x.XAPK") && is_bundle_name("x.apks") && is_bundle_name("x.apkm"));
    assert!(!is_bundle_name("x.apk") && !is_bundle_name("xapk") && !is_bundle_name("x.zip"));
}
