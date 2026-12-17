use super::*;

fn svg(body: &str) -> String {
    format!("<svg xmlns='http://www.w3.org/2000/svg' xmlns:xlink='http://www.w3.org/1999/xlink' width='20' height='20'>{body}</svg>")
}

fn pixel(p: &Picture) -> [u8; 4] {
    let data = p.image.as_bytes(0).expect("frame");
    let at = data.len() / 2 + (p.image.size(0).width.0 as usize / 2) * 4;
    [data[at], data[at + 1], data[at + 2], data[at + 3]]
}

fn png(side: u32) -> Vec<u8> {
    let mut out = Vec::new();
    image::RgbaImage::from_pixel(side, side, image::Rgba([250, 10, 20, 255])).write_to(&mut Cursor::new(&mut out), ImageFormat::Png).expect("png");
    out
}

fn base64(data: &[u8]) -> String {
    const SET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in data.chunks(3) {
        let n = (u32::from(c[0]) << 16) | (u32::from(*c.get(1).unwrap_or(&0)) << 8) | u32::from(*c.get(2).unwrap_or(&0));
        for i in 0..4 {
            out.push(if i <= c.len() { char::from(SET[(n >> (18 - 6 * i)) as usize & 63]) } else { '=' });
        }
    }
    out
}

fn draw(text: &str) -> Result<Picture, ImageIssue> {
    decode_image("a.svg", text.as_bytes())
}

#[test]
fn an_svg_cannot_read_files_from_the_disk() {
    let file = std::env::temp_dir().join(format!("orrery-svg-leak-{}.png", std::process::id()));
    std::fs::write(&file, png(20)).expect("png");
    for attr in ["href", "xlink:href"] {
        let p = draw(&svg(&format!("<image {attr}='{}' width='20' height='20'/>", file.to_string_lossy()))).expect("svg");
        assert_eq!(pixel(&p), [0, 0, 0, 0], "{attr}");
    }
    let inline = draw(&svg(&format!("<image href='data:image/png;base64,{}' width='20' height='20'/>", base64(&png(20))))).expect("svg");
    assert_eq!(pixel(&inline), [20, 10, 250, 255]);
    let _ = std::fs::remove_file(file);
}

#[test]
fn embedded_pictures_share_one_pixel_budget() {
    let mut big = png(1);
    big[16..24].copy_from_slice(&[0, 0, 0x27, 0x10, 0, 0, 0x27, 0x10]);
    let crc = crc32(&big[12..29]);
    big[29..33].copy_from_slice(&crc.to_be_bytes());
    assert_eq!(inner_pixels(&big), Some(100_000_000));
    let r = closed_resolver();
    assert!((r.resolve_data)("image/png", Arc::new(big), &usvg::Options::default()).is_none());
    assert!((r.resolve_data)("image/png", Arc::new(png(4)), &usvg::Options::default()).is_some());
    assert!((r.resolve_data)("image/svg+xml", Arc::new(vec![0x1f, 0x8b, 8]), &usvg::Options::default()).is_none());
}

fn crc32(data: &[u8]) -> u32 {
    !data.iter().fold(u32::MAX, |c, b| (0..8).fold(c ^ u32::from(*b), |c, _| if c & 1 == 1 { (c >> 1) ^ 0xedb8_8320 } else { c >> 1 }))
}

#[test]
fn a_huge_declared_size_is_drawn_small() {
    let p = draw("<svg xmlns='http://www.w3.org/2000/svg' width='900000' height='450000'><rect width='900000' height='450000' fill='#0000ff'/></svg>").expect("svg");
    assert_eq!((p.info.width, p.info.height), (900_000, 450_000));
    assert_eq!((p.image.size(0).width.0, p.image.size(0).height.0), (2048, 1024));
    assert_eq!(pixel(&p), [255, 0, 0, 255]);
}

#[test]
fn hostile_svg_is_refused_without_a_crash() {
    let deep = svg(&"<g>".repeat(300_000));
    assert!(matches!(draw(&deep), Err(ImageIssue::Unsupported(_))));
    let closed = svg(&format!("{}{}", "<g>".repeat(200_000), "</g>".repeat(200_000)));
    assert!(matches!(draw(&closed), Err(ImageIssue::Unsupported(_))));
    let near = svg(&format!("{}<rect width='20' height='20'/>{}", "<g opacity='0.99'>".repeat(900), "</g>".repeat(900)));
    let _ = draw(&near);
    let mut uses = String::from("<defs><g id='a0'><rect width='1' height='1'/></g>");
    for i in 1..30 {
        uses.push_str(&format!("<g id='a{i}'><use href='#a{0}'/><use href='#a{0}'/></g>", i - 1));
    }
    assert!(matches!(draw(&svg(&format!("{uses}</defs><use href='#a29'/>"))), Err(ImageIssue::Unsupported(_))));
    assert!(matches!(draw("hello"), Err(ImageIssue::Unsupported(5))));
    assert!(matches!(decode_image("a.svg", &[0x1f, 0x8b, 8, 0]), Err(ImageIssue::Unsupported(4))));
}

#[test]
fn rasters_are_probed_before_they_are_decoded() {
    let p = decode_image("a.png", &png(7)).map(|p| (p.info.width, p.info.height, p.image.frame_count())).ok();
    assert_eq!(p, Some((7, 7, 1)));
    let junk = decode_image("a.png", b"not an image").err();
    assert_eq!(junk, Some(ImageIssue::Unsupported(12)));
    let mut big = png(1);
    big[16..24].copy_from_slice(&[0, 0, 0x27, 0x10, 0, 0, 0x27, 0x10]);
    let crc = crc32(&big[12..29]);
    big[29..33].copy_from_slice(&crc.to_be_bytes());
    assert!(matches!(decode_image("a.png", &big), Err(ImageIssue::Pixels(10_000, 10_000, _))));
}

#[test]
fn reading_stops_at_the_size_limit() {
    let dir = std::env::temp_dir().join(format!("orrery-imgread-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let big = dir.join("big.svg");
    std::fs::write(&big, vec![b'a'; SVG_MAX_BYTES as usize + 1]).expect("big");
    assert_eq!(read_image(&big.to_string_lossy()), Err(ImageIssue::TooBig(SVG_MAX_BYTES + 1)));
    assert_eq!(read_image(&dir.join("none.png").to_string_lossy()), Err(ImageIssue::Unreadable));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn svg_text_is_drawn_with_system_fonts() {
    let t = std::time::Instant::now();
    let p = draw(&svg("<text x='0' y='18' font-size='20' font-family='Arial' fill='#ff0000'>MM</text>")).expect("svg");
    println!("first svg with text: {:?}", t.elapsed());
    let inked = p.image.as_bytes(0).expect("frame").chunks(4).filter(|c| c[3] > 0).count();
    assert!(inked > 50, "{inked}");
}
