# host-core i18n host strings (WP-04.7)

- `host-core/src/strings.rs`: `Strings` (24 trường `&'static str`, leak 1 lần mỗi locale) dựng từ `ui_base::i18n::host_t` khoá `host.{app,tray,notice,link,error,menu,move}.*`; `strings(&str)` / `strings_for(Locale)`. Mẫu động giữ nguyên `{n}` / `{port}` / `{reason}` cho chỗ gọi `replace` cũ. `tray_login` theo `Platform::current()` (`host.tray.login.mac|win`).
- `host-core/src/text/desk.rs`: `DeskText` giữ `Locale`, mọi câu từ `host.desk.*` (plural `{n}` dùng `Args::plural`, en 2 dạng, vi 1 dạng). `free_port_confirm` / `tg_receive_confirm` giờ trả `String`.
- Khoá nằm ở `ui-base/i18n/extra/{en,vi}.json` (85 khoá mỗi bên), không thuộc snapshot web: test `i18n_catalog`, `i18n_golden`, `i18n_owners` bỏ qua tiền tố `host.`. Nội dung notification do agent sinh không vào catalog.
- Test: `host-core/tests/host_strings.rs` (khoá en = vi, login mac / win, `Strings` khớp bảng cũ).
- Mac: `mac-i18n.md`.
