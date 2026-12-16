use core_vm::editor::colors::{alpha_first, css_color, find_colors, from_input_hex, parse_hex, parse_rgb_args, replace_rgb, to_input_hex, ColorFormat, Rgb, Rgba};
use core_vm::editor::outline::{declaration_query, outline, OutlineItem, SymbolKind};
use core_vm::editor::send_selection::{format_selection, line_range, mask_secrets, send_targets, SelectionInput, SelectionSend, SEND_MAX_LINES};
use core_vm::workspace::model::{Pane, PaneKind, PaneState};

const RED: Rgb = Rgb { r: 255, g: 0, b: 0 };

fn rgba(r: u8, g: u8, b: u8, a: f64) -> Rgba {
    Rgba { r, g, b, a }
}

#[test]
fn parse_hex_alpha_position() {
    assert_eq!(parse_hex("f00", false), Some(rgba(255, 0, 0, 1.0)));
    assert_eq!(parse_hex("ff000080", false), Some(rgba(255, 0, 0, 128.0 / 255.0)));
    assert_eq!(parse_hex("80ff0000", true), Some(rgba(255, 0, 0, 128.0 / 255.0)));
    assert_eq!(parse_hex("8f00", true), Some(rgba(255, 0, 0, f64::from(0x88u8) / 255.0)));
    assert_eq!(parse_hex("12345", false), None);
}

#[test]
fn parse_rgb_syntaxes() {
    assert_eq!(parse_rgb_args("255, 0, 0"), Some(rgba(255, 0, 0, 1.0)));
    assert_eq!(parse_rgb_args("255,0,0,0.5"), Some(rgba(255, 0, 0, 0.5)));
    assert_eq!(parse_rgb_args("100% 0% 0% / 50%"), Some(rgba(255, 0, 0, 0.5)));
    assert_eq!(parse_rgb_args("var(--x)"), None);
    assert_eq!(parse_rgb_args("${r}, 0, 0"), None);
}

#[test]
fn find_colors_offsets_and_formats() {
    let text = "a { color: #fff; background: rgba(0, 0, 0, .5) } Color(0xFF2196F3)";
    let found = find_colors(text, Some("css"));
    let texts: Vec<&str> = found.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(texts, ["#fff", "rgba(0, 0, 0, .5)", "Color(0xFF2196F3)"]);
    for c in &found {
        assert_eq!(&text[c.from..c.to], c.text);
    }
    assert_eq!(found[2].color, rgba(0x21, 0x96, 0xf3, 1.0));
    assert_eq!(found[2].format, ColorFormat::Flutter);
    assert_eq!(found[1].format, ColorFormat::Rgb);
}

#[test]
fn find_colors_utf16_offsets() {
    let found = find_colors("😀 #fff", Some("css"));
    assert_eq!((found[0].from, found[0].to), (3, 7));
}

#[test]
fn find_colors_alpha_by_grammar() {
    assert!((find_colors("<color name=\"x\">#80FF0000</color>", Some("xml"))[0].color.a - 128.0 / 255.0).abs() < 1e-9);
    let css = find_colors("color: #FF000080;", Some("css"));
    assert_eq!((css[0].color.r, css[0].color.g, css[0].color.b), (255, 0, 0));
    assert!(alpha_first(Some("dart")) && !alpha_first(Some("css")) && !alpha_first(None));
}

#[test]
fn find_colors_skips_lookalikes() {
    assert!(find_colors("#define X", Some("c")).is_empty());
    assert!(find_colors("&#123; a#bad this.#fade", Some("html")).is_empty());
    assert!(find_colors("#abcde #1234567", Some("css")).is_empty());
    assert!(find_colors("fixes #123 and #4567", Some("markdown")).is_empty());
    assert_eq!(find_colors("color #000", Some("css")).len(), 1);
}

#[test]
fn replace_rgb_hex() {
    assert_eq!(replace_rgb("#abc", &RED, Some("css")), "#f00");
    assert_eq!(replace_rgb("#abc", &Rgb { r: 0x12, g: 0x34, b: 0x56 }, Some("css")), "#123456");
    assert_eq!(replace_rgb("#abc8", &Rgb { r: 0x12, g: 0x34, b: 0x56 }, Some("css")), "#12345688");
    assert_eq!(replace_rgb("#AABBCC80", &RED, Some("css")), "#FF000080");
    assert_eq!(replace_rgb("#80AABBCC", &RED, Some("xml")), "#80FF0000");
    assert_eq!(replace_rgb("#8abc", &RED, Some("xml")), "#8f00");
}

#[test]
fn replace_rgb_functions_and_flutter() {
    assert_eq!(replace_rgb("rgba(1, 2, 3, 0.4)", &RED, Some("css")), "rgba(255, 0, 0, 0.4)");
    assert_eq!(replace_rgb("rgb(1 2 3 / 40%)", &RED, Some("css")), "rgb(255 0 0 / 40%)");
    assert_eq!(replace_rgb("rgb(10%,20%,30%)", &RED, Some("css")), "rgb(100%,0%,0%)");
    assert_eq!(replace_rgb("Color(0x802196F3)", &RED, Some("dart")), "Color(0x80FF0000)");
    assert_eq!(replace_rgb("Color(0xff2196f3)", &RED, Some("dart")), "Color(0xffff0000)");
}

#[test]
fn input_helpers() {
    assert_eq!(to_input_hex(&rgba(255, 8, 0, 0.5)), "#ff0800");
    assert_eq!(from_input_hex("#ff0800"), Some(Rgb { r: 255, g: 8, b: 0 }));
    assert_eq!(from_input_hex("red"), None);
    assert_eq!(css_color(&rgba(1, 2, 3, 0.5)), "rgb(1 2 3 / 0.5)");
}

fn names(items: Option<Vec<OutlineItem>>) -> Option<Vec<String>> {
    items.map(|v| {
        v.iter()
            .map(|i| {
                let kind = match i.kind {
                    SymbolKind::Class => "class",
                    SymbolKind::Function => "function",
                    SymbolKind::Method => "method",
                    SymbolKind::Type => "type",
                    SymbolKind::Heading => "heading",
                    SymbolKind::Key => "key",
                    SymbolKind::Selector => "selector",
                };
                format!("{}{kind}:{}@{}", "  ".repeat(i.depth), i.name, i.line)
            })
            .collect()
    })
}

fn strs(a: &[&str]) -> Option<Vec<String>> {
    Some(a.iter().map(|s| s.to_string()).collect())
}

#[test]
fn outline_typescript() {
    let src = ["export interface Opts { a: number }", "/* function hidden() {", "*/", "export class Store {", "  private load(id: string): Promise<void> {", "    if (x) {", "  }", "}", "export async function run() {}", "const add = (a: number, b: number) => a + b"].join("\n");
    assert_eq!(names(outline(&src, Some("typescript"))), strs(&["type:Opts@1", "class:Store@4", "  method:load@5", "function:run@9", "function:add@10"]));
}

#[test]
fn outline_python_kotlin_dart() {
    assert_eq!(names(outline("class A:\n    def go(self):\n        pass\ndef top():\n    pass", Some("python"))), strs(&["class:A@1", "  method:go@2", "function:top@4"]));
    assert_eq!(
        names(outline("data class User(val id: Int)\nobject Repo {\n    suspend fun load(id: Int): User = TODO()\n}", Some("kotlin"))),
        strs(&["class:User@1", "class:Repo@2", "  function:load@3"])
    );
    assert_eq!(names(outline("class Home extends StatelessWidget {\n  Widget build(BuildContext context) {\n  }\n}", Some("dart"))), strs(&["class:Home@1", "  method:build@2"]));
}

#[test]
fn outline_markdown_json_yaml_css() {
    assert_eq!(names(outline("# Title\ntext\n## Part", Some("markdown"))), strs(&["heading:Title@1", "  heading:Part@3"]));
    assert_eq!(names(outline("{\n  \"name\": \"x\",\n  \"dev\": { \"a\": 1,\n    \"b\": 2 }\n}", Some("json"))), strs(&["key:name@2", "key:dev@3"]));
    assert_eq!(names(outline("name: x\nscripts:\n  dev: y", Some("yaml"))), strs(&["key:name@1", "key:scripts@2"]));
    assert_eq!(names(outline(".a, .b {\n}\n@media (x) {\n  .c {\n}", Some("css"))), strs(&["selector:.a, .b@1", "selector:@media (x)@3"]));
    assert_eq!(outline("x", Some("toml")), None);
    assert_eq!(outline("x", None), None);
}

#[test]
fn outline_rust_go_and_crlf() {
    assert_eq!(names(outline("pub struct A;\nimpl A {\n    pub fn go(&self) {}\n}\r\nfn top() {}", Some("rust"))), strs(&["type:A@2", "  function:go@3", "function:top@5"]));
}

#[test]
fn declaration_query_escapes() {
    assert_eq!(declaration_query("a.b"), "\\b(?:function|class|def|fun|func|fn|const|let|var|val|interface|type|enum|struct)\\s+a\\.b\\b");
}

const BASE_PATH: &str = "F:\\work\\app\\src\\main.ts";

fn input<'a>(from: usize, to: usize, code: &'a str, lang: Option<&'a str>) -> SelectionInput<'a> {
    SelectionInput { path: BASE_PATH, cwd: Some("F:\\work\\app"), win: true, from, to, code, lang }
}

#[test]
fn selection_one_and_many_lines() {
    let r = format_selection(&input(12, 12, "const a = 1\n", Some("typescript")));
    assert_eq!(r, SelectionSend { text: "@src/main.ts:12\n```typescript\nconst a = 1\n```\n".into(), full: true });
    assert_eq!(format_selection(&input(3, 5, "a\r\nb\r\nc\r\n\r\n", None)).text, "@src/main.ts:3-5\n```\na\nb\nc\n```\n");
    assert!(format_selection(&input(9, 4, "x", None)).text.starts_with("@src/main.ts:4-9\n"));
}

#[test]
fn selection_over_limit_sends_reference_only() {
    let r = format_selection(&input(1, SEND_MAX_LINES + 1, "secret code", Some("ts")));
    assert_eq!(r, SelectionSend { text: format!("@src/main.ts:1-{} ", SEND_MAX_LINES + 1), full: false });
    assert!(format_selection(&input(1, SEND_MAX_LINES, "x", None)).full);
}

#[test]
fn selection_paths() {
    let mut i = input(1, 2, "x", None);
    i.cwd = Some("f:\\WORK\\app\\");
    assert_eq!(format_selection(&i).text.lines().next(), Some("@src/main.ts:1-2"));
    i.cwd = Some("F:\\other");
    assert_eq!(format_selection(&i).text.lines().next(), Some("@F:/work/app/src/main.ts:1-2"));
    let q = SelectionInput { path: "/p/my app/a.kt", cwd: Some("/p"), win: false, from: 2, to: 3, code: "x", lang: None };
    assert_eq!(format_selection(&q).text.lines().next(), Some("@\"my app/a.kt\":2-3"));
}

#[test]
fn selection_fence_and_masking() {
    assert_eq!(format_selection(&input(1, 2, "```\nx\n```", Some("md"))).text, "@src/main.ts:1-2\n````md\n```\nx\n```\n````\n");
    let r = format_selection(&input(1, 2, "const apiKey = \"abcd1234efgh\"\nfetch(u, { headers: { Authorization: `Bearer abcdefghijklmnop` } })", None));
    assert!(!r.text.contains("abcd1234efgh") && !r.text.contains("abcdefghijklmnop"));
}

#[test]
fn mask_secrets_cases() {
    assert!(!mask_secrets(&format!("const t = \"ghp_{}\"", "a".repeat(30))).contains("ghp_"));
    assert!(!mask_secrets("AWS=AKIAABCDEFGHIJKLMNOP").contains("AKIA"));
    assert_eq!(mask_secrets("password: \"hunter22\""), "password: \"•••\"");
    assert_eq!(mask_secrets("API_TOKEN=abc123def456ghi"), "API_TOKEN=•••");
    assert_eq!(mask_secrets("-----BEGIN RSA PRIVATE KEY-----\nMIIE\n-----END RSA PRIVATE KEY-----"), "•••");
    assert_eq!(mask_secrets("token: string"), "token: string");
    assert_eq!(mask_secrets("val tokenizer = Tokenizer()"), "val tokenizer = Tokenizer()");
    assert_eq!(mask_secrets("a=1\nsecret=abcdefghijk1\nb=2"), "a=1\nsecret=•••\nb=2");
}

#[test]
fn line_range_collapses() {
    assert_eq!(line_range(4, 4), "4");
    assert_eq!(line_range(4, 7), "4-7");
}

fn pane(key: &str, f: impl FnOnce(&mut Pane)) -> Pane {
    let mut p = Pane::new(key, "claude", PaneState::Running);
    p.kind = Some(PaneKind::Term);
    p.cwd = Some("F:\\work\\app".into());
    f(&mut p);
    p
}

#[test]
fn send_targets_filters_and_sorts() {
    let file = "F:\\work\\app\\src\\a.ts";
    let panes = vec![
        pane("a", |p| p.focused_at = Some(10.0)),
        pane("b", |p| {
            p.preset = "codex".into();
            p.focused_at = Some(50.0);
        }),
        pane("c", |p| {
            p.preset = "shell".into();
            p.focused_at = Some(99.0);
        }),
        pane("d", |p| {
            p.state = PaneState::Exited;
            p.focused_at = Some(98.0);
        }),
        pane("e", |p| {
            p.cwd = Some("F:\\work\\elsewhere".into());
            p.focused_at = Some(97.0);
        }),
        pane("f", |p| {
            p.kind = Some(PaneKind::File);
            p.focused_at = Some(96.0);
        }),
    ];
    let keys: Vec<&str> = send_targets(&panes, file, Some("F:\\work\\app")).iter().map(|p| p.key.as_str()).collect();
    assert_eq!(keys, ["b", "a"]);
    let parent = vec![pane("p", |p| p.cwd = Some("F:\\work".into()))];
    assert_eq!(send_targets(&parent, file, None).len(), 1);
    let shell_now = vec![pane("s", |p| p.agent = Some("shell".into()))];
    assert!(send_targets(&shell_now, file, Some("F:\\work\\app")).is_empty());
}
