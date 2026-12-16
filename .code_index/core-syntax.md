# core-syntax: tô cú pháp tree-sitter (WP-04.13 phần chung)

Đường vào: `apps/core/crates/core-syntax/src/lib.rs`. Crate lá, không IO, không phụ thuộc crate Orrery khác. Chủ duy nhất (SPEC-04 Z3). Widget win / mac gọi qua `ffi-swift` (`syntax_spans`, chưa làm) hoặc trực tiếp (win).

## Module

```
lib.rs     highlight(lang, text, range) -> Vec<Span>, within_limit, MAX_HIGHLIGHT_CHARS, MAX_FILE_BYTES, Span
lang.rs    Lang (32), SUPPORTED, Lang::from_name (đuôi file / tên shiki), id
grammar.rs Lang::language, query_source (ghép query nền), query cache OnceLock
queries/kotlin.scm  query tự viết (kotlin-ng không kèm highlights)
engine.rs  Highlighter: set_text, edit(start, old_len, replacement) tăng dần, highlight(range)
paint.rs   gộp capture chồng nhau thành span không chồng, đã sort
scope.rs   Scope (8) + scope_of(capture)
tests.rs   golden mỗi ngôn ngữ (32), edit tăng dần == parse đầy đủ, range, ngưỡng
tests/shiki_golden.rs  tỉ lệ khớp scope theo byte với tests/fixtures/<lang>.json (shiki), sàn FLOORS từng ngôn ngữ
tests/samples/<lang>.txt  mẫu; fixtures sinh bằng `node scripts/syntax-golden.mjs` (`--check` cho CI)
```

## API

- `Span { start, end, scope }`: offset **byte** UTF-8 trong `text`, sort tăng, không chồng, không gộp khoảng trắng không có scope. Text không có scope thì không có span (vẽ màu mặc định).
- `highlight(lang, ...)`: `lang` là tên hoặc đuôi (`rs`, `ts`, `yml`, `shellscript`...). Ngôn ngữ lạ hoặc quá ngưỡng trả `Vec` rỗng (render plain). Mỗi lần gọi parse lại từ đầu; dùng cho file nhỏ hoặc viewer.
- `Highlighter::new(Lang)`, `set_text`, `edit(start_byte, old_len, replacement) -> bool` (false nếu sai biên byte / char), `highlight(range)`. Tree cũ tái dùng (`Tree::edit` + parse có `old_tree`), span chỉ tính trong `range` (cửa sổ nhìn thấy). Test `incremental_edit_matches_full_parse`.
- `Scope` khớp 7 token theme web `--ccm-syn-*` (keyword, string, number, comment, type, func, var) + `Punct` (= `--ccm-well-ink`): `Scope::token()` trả tên token, native map sang `ThemeTokens.syn_*` (`ui-base/theme/generated.rs`).

## Ngưỡng (FPN-011)

Không tô khi text > 400 000 ký tự UTF-16 (`HIGHLIGHT_MAX_CHARS` web `highlightCore.ts`) hoặc > 2 MiB (`MAX_FILE_BYTES`, `core-desk/files.rs`). `within_limit(text)` cho UI hiện dòng "plain".

## Map capture -> Scope (bám shiki css-variables theme)

comment -> Comment; string / escape / character -> String; number / boolean / constant -> Number; keyword / operator / tag -> Keyword; type / constructor / namespace / attribute / label -> Type; function / method / macro -> Func; variable / property / parameter -> Var; punctuation / delimiter -> Punct; markdown title -> Keyword, literal -> String, link -> Type. Capture bắt đầu `_` hoặc lạ bị bỏ.
Chồng nhau: node hẹp hơn thắng, cùng độ rộng thì pattern sau thắng (`paint.rs`).

## Ngôn ngữ (17 Lang, ~35 tên / đuôi)

rust, javascript (+jsx), typescript, tsx, python, json (+jsonc, json5), html, css, bash (sh, zsh), go, java, c, cpp, yaml, toml, markdown (chỉ block, không inline, không tô code trong fence), xml (+svg, plist).
Thêm (WP-04.13 more, 15): scss, less (query css + query riêng), kotlin (`kt`, `kts`; query tự viết), swift, csharp (`cs`), php, ruby (`rb`), sql (`tree-sitter-sequel`), lua, dart, powershell (`ps1`), diff (`patch`), ini (`cfg`), make (`makefile`, `mk`), bat (`cmd`).
Bỏ: dockerfile (crate 0.2.0 phụ thuộc tree-sitter 0.20), groovy (không kèm highlights), vue / astro (không có crate), svelte (cần injection html / js / css). Thêm một ngôn ngữ: crate + biến thể `Lang` + `lang.rs` + `grammar.rs` + `Case` trong `tests.rs` + `tests/samples/<id>.txt` + chạy `syntax-golden.mjs` + dòng `FLOORS`.

Golden shiki: css-variables của shiki không có scope Type và ít tô punctuation; Var và không scope coi là một. Test in `strict` (mọi ký tự không trắng) và `recall` (ký tự shiki tô keyword / string / number / comment / func); số thật trong `.planning/native-ui/wp/WP-04.13-syntax-more-report.md`.

## Phụ thuộc (grammar có sẵn trong registry, không có trong Cargo.lock cũ)

`tree-sitter 0.27`, `streaming-iterator 0.1`, 31 crate grammar (16 cũ + `tree-sitter-{scss,less,kotlin-ng,swift,c-sharp,php,ruby,sequel,lua,dart,powershell,diff,ini,make,batch}`), dev-dep `serde_json`. Biên dịch parser C bằng `cc`. Dung lượng binary ước 4 đến 8 MB (chưa đo, không build release).

## Bẫy

- Mỗi grammar xuất tên hằng khác nhau (`HIGHLIGHT_QUERY` / `HIGHLIGHTS_QUERY`); typescript / tsx / cpp cần ghép query của ngôn ngữ nền (js, c) trước.
- html: dấu nháy không thuộc `attribute_value`; xml tương tự.
- Offset là byte; native UTF-16 (NSString / GPUI) phải đổi.

`streaming-iterator` là dep được phép trong bảng cạnh `layer-rules` (rules.rs) cho core-syntax; `qrcode` (default-features off) cho core-vm.
