mod support;

#[test]
#[ignore = "ghi lại fixture tổng hợp: cargo test -p term-core --test gen_fixtures -- --ignored"]
fn write_synthetic_fixtures() {
    let dir = support::fixtures_dir().join("bytes");
    std::fs::create_dir_all(&dir).unwrap();
    for case in support::all() {
        std::fs::write(dir.join(format!("{}.bin", case.name)), case.bytes()).unwrap();
        let json = serde_json::to_string_pretty(&case.meta()).unwrap();
        std::fs::write(dir.join(format!("{}.json", case.name)), json + "\n").unwrap();
    }
}
