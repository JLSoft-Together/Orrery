use std::fmt::Write;
use ui_base::term_palette::TermPalette;
use ui_base::theme::elevation::Chrome;
use ui_base::theme::generated;
use ui_base::theme::resolve::{db, resolve, ThemeInputs};

const GOLDEN: &str = include_str!("golden/variants-frozen.txt");

fn fnv(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

fn fingerprint(v: &generated::Variant) -> String {
    let inputs = ThemeInputs::default();
    let map = resolve(db(), v.theme, v.scheme, &inputs).unwrap();
    let mut s = String::new();
    for (k, val) in &map {
        writeln!(s, "{k}={val}").unwrap();
    }
    writeln!(s, "{:?}", Chrome::of_map(&map, v.scheme)).unwrap();
    writeln!(s, "{:?}", generated::shape(v.theme)).unwrap();
    writeln!(s, "{:?}", TermPalette::for_theme(v.theme, v.scheme, &inputs, false)).unwrap();
    format!("{} {} {:016x}", v.key, map.len(), fnv(&s))
}

#[test]
fn the_28_older_variants_keep_every_value_and_position() {
    let want: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(want.len(), 28);
    let got: Vec<String> = generated::VARIANTS.iter().take(28).map(fingerprint).collect();
    assert_eq!(got, want);
}
