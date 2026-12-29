# _meta: thay đổi gần đây

- 2026-12-29 dọn md: xoá 812 tài liệu cũ (`.planning`, docs superpowers, `.code_index/archive`, 5 file `Plan ...` ở gốc), bản cũ ở lịch sử git trước nhánh `chore/md-cleanup`; `.bug_feedback` gộp vào `bug_pool`
- 2026-12-24 mac D1: Settings gom nhóm nav + tab, bỏ trang Kết nối, thêm trang Điện thoại / Telegram / Android; mac-settings-page.md, mac-settings-connect.md
- 2026-12-24 5.0.0: `prefs_boot::read_windows` bỏ export cũ khi đã có `webstorage-imported`; win nút gửi thử thông báo dùng `vm/notify.rs::NotifySink`, Telegram phân biệt mất mạng với token sai và báo khi chưa có nhóm; README + ảnh mới; win-window.md
- 2026-12-24 `scripts/dist-native.mjs`: `retry` cho `hdiutil create / detach / convert` (máy macOS trên CI hay báo Resource busy)
- 2026-12-24 5.0.1 win: `window/zoom.rs` zoom cả cửa sổ bằng WM_DPICHANGED (không dùng rem vì UI dùng px); `term/clip.rs` phím Enter / copy / dán / cuộn / link; `rail/row_menu.rs` menu mọi loại dòng; `SheetRow.switch`; win-window.md, win-rail.md, win-term.md
- 2026-12-24 5.0.1: khung Chat win gửi thật qua `PaneInput::prompt` (`chat_pane.rs`), sửa trùng font Cascadia Mono, Enter / dán ảnh cho Claude gõ tay trong shell; mac làm song song (`TermKeys`, `HubTerminalView+Clip`, `ChatComposer`)
- 2026-12-24 soát terminal: win `term/mouse.rs` báo click / kéo chuột cho chương trình bật mouse mode, Ctrl / Shift + Insert; mac Option + Enter = LF ở pane agent (`TermKeys.newlineMods`), kéo thả tệp giữ dấu cách cuối (`TerminalRegistry.pasteKeepingGap`), `TerminalHostView.place` không gán frame rỗng, `sizeChanged` bỏ kích thước < 2 cột
- 2026-12-24 Orbit tạm ẩn: win `ORBIT_ENABLED` (`app/root.rs`, mặc định false; `Services.orbit_forced` cho test) chặn `show_page` / `Command::Orbit` / palette / rail stop / menu rail `ShowInOrbit` (`MenuFacts.orbit`); mac `CommandId.orbitEnabled` (`OrreryUI/Keys/Shortcuts.swift`, `AppModel.orbitEnabled`) ẩn rail stop + hàng orbit/tasks + menu View + mục "detail"; Compact giữ nguyên. Bật lại: đổi 2 cờ thành true
- 2026-12-24 terminal win: thứ tự khoá, replay chỉ vẽ, HubPane Drop, thả tệp đúng group, kéo chọn ra ngoài pane (xem `win-term.md`)
- 2026-12-24 5.0.3: `core-desk/update/native.rs::fetch_native` đi theo redirect 302 của GitHub (max 5 hop, `is_allowed_native_hop`); trước đó mọi bản 5.x báo lỗi `feed`
- 2026-12-30 win: Shift + Enter trong `claude` gõ tay ở pane `cmd.exe` xuống dòng (nhận diện Claude khi thiếu `provider`, xem `win-term.md`); gửi comment diff liệt kê mọi session còn sống (`app/tools.rs::comment_targets`)
- 2026-12-30 win: kéo tệp / thư mục từ cây Files thả vào pane agent thành `@path` (xem `win-term.md`)
- 2026-12-30 win + mac: menu chuột phải cây Files có "Mở trong File Explorer" / "Mở trong Finder" (`files.entry.reveal`)
- 2026-12-30 win: `claude` gõ tay trong pane shell biến tab đó thành session (không mở tab thứ hai); session mới vào đúng branch thay vì "no branch" (xem `win-workspace.md`)
- 2026-12-30 bỏ hẳn Office: xoá nguồn ảnh assets-src, package habblaud, hàng Settings `office` / `help-habblaud`, phím `monitorMode`, message `office.*`, chuỗi i18n, docs / plan Office
- 2026-12-30 packages/shared: xoá 48 file `.ts` không còn ai dùng từ khi bỏ web UI; giữ types, status, remote, remoteLayout, inbox, pty, sensitive, resources, promptSearch, transcriptSearch, `test/toolSummary.cases.json`; xoá cả type TS sinh (gen) + script ts-gen và bước parity trong `scripts/qa-fast.mjs`, dev-dependency ts-rs + mọi attribute `ts(..)` trong `ui-api`
- 2026-12-30 win: đóng hết pane của một project thì project rời rail khi agent đã dừng (`features/workspace/leave.rs`, xem `win-rail.md`)
- 2026-12-30 win + mac: dialog Đính kèm có thumbnail ảnh, nhận kéo thả, Ctrl+V và file copy từ Explorer (`ui/kit/sheet_thumb.rs`, xem `win-attach.md`, `mac-agent-tools.md`)
