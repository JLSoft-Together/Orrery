# ORCA-OP1: token, theme, font theo Orca
- Spec: `SPEC-12-orca-parity.md` mục 2 (dòng OP1), 3, 4, 5; `SPEC-12a-orca-token-chu.md` toàn bộ; hằng số kích thước ở `SPEC-12b-orca-vung.md`. Quyết định: `DECISIONS.md` mục 2026-12-18.
- Vùng file sở hữu: đúng dòng OP1. Cấm: `features/**`, `ui/kit/**`, `app/**`, `apps/web/**`, `host-core/**`, `core-desk/**`.
- Việc:
  1. Theme `neutral-dark` / `neutral-light` sinh qua nguồn JSON native mới + `gen-theme-native.mjs` (không sửa tay `generated.rs`); theme không hiện trong UI Vue. Shape riêng.
  2. `ThemeId::for_os` trả theme mới khi chưa lưu; đã lưu thì giữ.
  3. Font Geist + Geist Mono bản TTF từ nguồn chính thức (vercel/geist-font, OFL 1.1), kèm file giấy phép; ký tự thiếu dùng font dự phòng. Không tải gì khác.
  4. `ui/tokens.rs`: khai đủ hằng số của SPEC-12b, chưa đổi chỗ dùng.
  5. `THIRD_PARTY_NOTICES` ở gốc repo (Orca MIT, Geist OFL).
- Test: `orca_tokens.rs` (đúng từng byte gồm alpha), 28 biến thể cũ không đổi giá trị nào, prefs giữ theme, mọi ký tự i18n en + vi có glyph, contrast, test đếm cứng cập nhật có lý do.
- Không hạ ngưỡng, không xoá test để xanh. Chạy kiểm codegen cho phần Swift, ghi CHƯA BUILD MAC.
- Model: opus. Report: `ORCA-OP1-report.md`.

## Nhật ký
- Việc 1: theme neutral-light / neutral-dark sinh từ `ui-base/src/theme/native-themes.json`, khoá phụ ở `theme/extra.rs` (57 khoá), bóng nhiều lớp, 28 biến thể cũ khớp golden lấy từ HEAD; test ui-base 79 đạt, 1 đỏ ngoài gói (`i18n_keys_match_web_snapshot`: khoá i18n agent khác vừa thêm, chưa có trong snapshot web).
- Việc 3: Geist + Geist Mono v1.8.2 (bản 1.802, đúng bản Orca dùng) qua gen-fonts-native, ghim SHA-256, `--check` đạt.
- Việc 4: `ui/tokens/{shell,parts}.rs` khai số đo SPEC-12b, `Type` thêm bậc 10/11/12.5/18/20/24 và line-height. Việc 5: `THIRD_PARTY_NOTICES`.
- Việc 2: `ThemeId::for_os` trả neutral, theme đã lưu giữ nguyên (30 biến thể qua file prefs); test liên quan `apps/win` xanh.
- Soát cuối: clippy sạch, test xanh trừ `arch` đỏ 1 vì khoá `changes.noStaged.title` của agent khác; chụp 8 ảnh, CHƯA NHÌN.
