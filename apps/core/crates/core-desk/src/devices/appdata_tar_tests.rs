use super::*;

fn tar_of(entries: &[(&str, u8, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    for (path, kind, data) in entries {
        let mut h = [0u8; 512];
        h[..path.len()].copy_from_slice(path.as_bytes());
        h[100..108].copy_from_slice(b"0000600\0");
        h[124..136].copy_from_slice(format!("{:011o}\0", data.len()).as_bytes());
        h[148..156].copy_from_slice(b"        ");
        h[156] = *kind;
        h[257..263].copy_from_slice(b"ustar\0");
        let sum: u64 = h.iter().map(|b| *b as u64).sum();
        h[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
        out.extend_from_slice(&h);
        out.extend_from_slice(data);
        out.extend(std::iter::repeat_n(0u8, (512 - data.len() % 512) % 512));
    }
    out.extend_from_slice(&[0u8; 1024]);
    out
}

fn manifest(pkg: &str) -> Manifest {
    Manifest::new(pkg, Some(7), 1_700_000_000_000.0)
}

fn archive(device: &[u8], pkg: &str) -> Vec<u8> {
    let mut out = Vec::new();
    write_export(device, &manifest(pkg), &mut out).unwrap();
    out
}

#[test]
fn clean_entry_path_blocks_traversal_and_absolute() {
    assert_eq!(clean_entry_path("databases/a.db").as_deref(), Some("databases/a.db"));
    assert_eq!(clean_entry_path("./shared_prefs/").as_deref(), Some("shared_prefs"));
    for bad in ["../x", "files/../../x", "/etc/passwd", "files//a", "files/./a", "cache/a", "databases/a\\b", "files/a\nb", "", "orrery-appdata.json", "files/.."] {
        assert_eq!(clean_entry_path(bad), None, "{bad}");
    }
}

#[test]
fn manifest_roundtrip_and_rules() {
    let m = manifest("com.ex");
    assert_eq!(Manifest::parse(&m.to_json()), Some(m));
    assert_eq!(Manifest::parse(b"{\"format\":2,\"pkg\":\"com.ex\"}"), None);
    assert_eq!(Manifest::parse(b"{\"format\":1,\"pkg\":\"bad pkg\"}"), None);
    assert_eq!(Manifest::parse(b"nope"), None);
}

#[test]
fn export_then_import_roundtrip() {
    let device = tar_of(&[("shared_prefs", b'5', b""), ("shared_prefs/p.xml", b'0', b"<map/>"), ("databases/a.db", b'0', b"SQLite"), ("databases/a.db-wal", b'0', b"w"), ("files/sub/x.bin", b'0', &[1, 2, 3])]);
    let packed = archive(&device, "com.ex");
    let imp = read_import(packed.clone(), "com.ex").unwrap();
    assert_eq!(imp.manifest.version_code, Some(7));
    assert_eq!(imp.files, 4);
    assert_eq!(imp.bytes, 6 + 6 + 1 + 3);
    assert_eq!(imp.databases, vec!["a.db".to_string(), "a.db-wal".to_string()]);
    let again = parse_tar(&imp.tar).unwrap();
    assert!(again.iter().all(|r| r.name != MANIFEST_NAME));
    assert_eq!(again.len(), 5);
}

#[test]
fn export_skips_links_and_bad_paths() {
    let device = tar_of(&[("files/ok", b'0', b"1"), ("files/link", b'2', b""), ("cache/x", b'0', b"2"), ("files/../evil", b'0', b"3")]);
    let mut out = Vec::new();
    let p = write_export(&device, &manifest("com.ex"), &mut out).unwrap();
    assert_eq!((p.files, p.skipped), (1, 3));
}

#[test]
fn export_without_files_is_empty() {
    let device = tar_of(&[("files", b'5', b"")]);
    assert_eq!(write_export(&device, &manifest("com.ex"), &mut Vec::new()).unwrap_err(), ArchiveError::Empty);
}

#[test]
fn import_rejects_other_package() {
    let packed = archive(&tar_of(&[("files/a", b'0', b"1")]), "com.ex");
    assert_eq!(read_import(packed.clone(), "com.other").unwrap_err(), ArchiveError::Mismatch);
}

#[test]
fn import_rejects_traversal_symlink_and_missing_manifest() {
    let m = manifest("com.ex").to_json();
    let evil = tar_of(&[(MANIFEST_NAME, b'0', &m), ("files/../../evil", b'0', b"x")]);
    assert_eq!(read_import(evil.clone(), "com.ex").unwrap_err(), ArchiveError::Unsafe);
    let abs = tar_of(&[(MANIFEST_NAME, b'0', &m), ("/data/evil", b'0', b"x")]);
    assert_eq!(read_import(abs.clone(), "com.ex").unwrap_err(), ArchiveError::Unsafe);
    let link = tar_of(&[(MANIFEST_NAME, b'0', &m), ("files/l", b'2', b"")]);
    assert_eq!(read_import(link.clone(), "com.ex").unwrap_err(), ArchiveError::Unsafe);
    let none = tar_of(&[("files/a", b'0', b"x")]);
    assert_eq!(read_import(none.clone(), "com.ex").unwrap_err(), ArchiveError::Bad);
}

#[test]
fn import_rejects_corrupt_and_truncated() {
    let mut packed = archive(&tar_of(&[("files/a", b'0', b"hello")]), "com.ex");
    let cut = packed[..packed.len() - 1600].to_vec();
    assert_eq!(read_import(cut.clone(), "com.ex").unwrap_err(), ArchiveError::Bad);
    packed[3] ^= 0x55;
    assert_eq!(read_import(packed.clone(), "com.ex").unwrap_err(), ArchiveError::Bad);
    assert_eq!(read_import(b"garbage".to_vec(), "com.ex").unwrap_err(), ArchiveError::Bad);
}

#[test]
fn long_paths_use_prefix_and_gnu_longname_is_read() {
    let name = format!("files/{}/{}", "d".repeat(80), "f".repeat(60));
    let mut with_nul = name.clone().into_bytes();
    with_nul.push(0);
    let long_entry = tar_of(&[("././@LongLink", b'L', &with_nul)]);
    let mut device = long_entry[..long_entry.len() - 1024].to_vec();
    device.extend_from_slice(&tar_of(&[("files/short", b'0', b"q")]));
    let raws = parse_tar(&device).unwrap();
    assert_eq!(raws[0].name, name);
    let packed = archive(&device, "com.ex");
    let imp = read_import(packed.clone(), "com.ex").unwrap();
    assert_eq!(parse_tar(&imp.tar).unwrap()[0].name, name);
}

#[test]
fn size_over_buffer_is_bad() {
    let mut t = tar_of(&[("files/a", b'0', b"x")]);
    t[124..136].copy_from_slice(b"77777777777\0");
    let sum: u64 = t[..512].iter().enumerate().map(|(i, b)| if (148..156).contains(&i) { 32 } else { *b as u64 }).sum();
    t[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    assert_eq!(parse_tar(&t).err(), Some(ArchiveError::Bad));
}

#[test]
fn setuid_and_setgid_bits_are_stripped() {
    let mut device = tar_of(&[("files/a", b'0', b"x")]);
    device[100..108].copy_from_slice(b"0006755\0");
    let sum: u64 = device[..512].iter().enumerate().map(|(i, b)| if (148..156).contains(&i) { 32 } else { *b as u64 }).sum();
    device[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    let imp = read_import(archive(&device, "com.ex"), "com.ex").unwrap();
    assert_eq!(parse_tar(&imp.tar).unwrap()[0].mode, 0o755);
}

#[test]
fn import_repack_in_place_keeps_content() {
    let device = tar_of(&[("files/a", b'0', b"hello"), ("files/b", b'0', &[7u8; 700]), ("databases/x.db", b'0', b"SQLite")]);
    let imp = read_import(archive(&device, "com.ex"), "com.ex").unwrap();
    let raws = parse_tar(&imp.tar).unwrap();
    assert_eq!(raws.len(), 3);
    assert_eq!(&imp.tar[raws[1].start..raws[1].start + raws[1].size], &[7u8; 700][..]);
    assert_eq!(imp.tar.len() % 512, 0);
}
