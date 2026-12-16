use core_vm::fonts::{list, Kind};

fn web_ids(section: &str) -> Vec<String> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../web/src/core/lib/fonts.ts");
    let src = std::fs::read_to_string(path).expect("fonts.ts");
    let start = src.find(section).expect(section);
    let body = &src[start..];
    let end = body.find("\n]").expect("end");
    body[..end].lines().filter_map(|l| l.split("id: '").nth(1)).map(|r| r.split('\'').next().unwrap().to_owned()).collect()
}

fn ids(kind: Kind) -> Vec<String> {
    list(kind).iter().map(|e| e.id.clone()).collect()
}

#[test]
fn fonts_catalog_matches_web_order() {
    assert_eq!(ids(Kind::Code), web_ids("export const CODE_FONTS"));
    assert_eq!(ids(Kind::Ui), web_ids("export const UI_FONTS"));
}
