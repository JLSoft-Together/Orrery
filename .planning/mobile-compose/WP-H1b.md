# MC-H1b Gateway giả đầy đủ + QA 20 hàng CHƯA KIỂM (A33)

- Mục tiêu: (1) đưa gateway giả có vá (chat, role, PTY 3000 dòng, xem `WP-H1-report.md` Bước 1) vào repo ở `apps/android/tool/gateway/` (Rust hoặc Node, chạy 1 lệnh, có README ngắn ở report thay cho comment), mở rộng đủ để QA các hàng CHƯA KIỂM của MC-H1: role view / chat (B5, danger dialog), inbox (D4, G5), trạng thái các máy (E2), settings (F1), Quỹ đạo / monitor (B7), queue (B6), prompts (B9, G4), viewers / diff / git / run (C1-C4), testdev / pipeline (E1, E2), media / clip / checklist (B8) nếu protocol cho phép. Protocol lấy từ `apps/core/crates/core-remote-proto`, `docs/remote-integration.md`; không đoán format không có tài liệu. (2) QA trên A33 từng hàng, cập nhật bảng.
- LUẬT MÁY (sau sự cố 17/12 02:55 đè app thật): TRƯỚC MỖI lần `adb install` chạy `aapt2 dump badging <apk>` và chỉ cài nếu package đúng `dev.ccm.orrery.remote.dev`. Tuyệt đối không cài / gỡ / clear / launch `dev.ccm.orrery.remote`. Serial `RFCTB05YJWJ`, emulator 127.0.0.1:* không đụng.
- Không sửa `apps/mobile`, `apps/core` source (chỉ đọc proto), `apps/win`, `apps/mac`. Sửa bug Compose nhỏ trong 1 feature được (ghi file), lỗi lớn ghi report.
- Môi trường: như `WP-H1-report.md` + `WP-H2-report.md`.
- Lệnh tự kiểm: `./gradlew :app:testDebugUnitTest` sau mỗi lần sửa code app; test cho gateway nếu viết logic.
- Xong: gỡ `adb reverse`, dừng gateway, trả setting, tắt màn hình, xoá file tạm trên máy.
- Report: `.planning/mobile-compose/WP-H1b-report.md` (bảng 20 hàng ĐẠT / LỖI / CHƯA KIỂM + lý do).

## Nhật ký
- 2026-12-17 audit: đọc proto/docs §4, role.rs + viewer_map.rs host-core (chỉ đọc), parser Kotlin từng feature. Chọn Rust (dùng core-remote-proto) thay Node vì Noise + frame đã có.
- Gateway mới `apps/android/tool/gateway/` (bin `orrery-fake-gateway`): hello role / caps / dangerRules, role gate đúng bảng NEEDS (denied + detail role), 7 pane (menu / question / clash / failed / done), queue (ws.reply needsAuth, ws.menu, ws.snooze), machine.state, pipeline.get, qa.*, prompts.*, checklist.*, clip, fs.put, git / log / branch / run. Cổng điều khiển 47812 (role, ask, event, clip, drop). `cargo test`: 11 xanh. Chưa chạy với app.
- 03:56 cài APK .dev (aapt2 badging package=dev.ccm.orrery.remote.dev OK), pm clear .dev, adb reverse 47811, am start pairQr
- QA máy thật (gateway mới + .dev): E2 machine.state + handoff, pipeline.get + ws.merge, Cần bạn (ws.menu, ws.snooze 15p), Tất cả inbox, chat role full / chat / view, danger rule (rm -rf build gửi authed:true vì máy không có khoá màn hình): ĐẠT.
- LỖI THẬT: mở "Xem terminal" làm app CRASH. PatternSyntaxException `\{([A-Za-z_][A-Za-z0-9_]*)}` ở feature/quickcmd/domain/QuickCmd.kt:10 (ICU Android không nhận `}` trần, JVM unit test không bắt được). Đã sửa thành `\}` (cần build lại + cài lại .dev).
- Ghi chú: IME Telex trên A33 biến "push" thành "púh" khi adb input text; dùng chuỗi không dấu thanh ("rm -rf build").
- 04:01 rebuild debug + cài lại .dev (badging OK)
- prompts B9: strip, thêm, xoá (confirm), Quick command G4 (pin + {branch} -> pty 'git checkout main\r'): ĐẠT
- viewers: explorer, file view/edit/save (fs.write base ok), changes stage/unstage/discard confirm OK; commit bar bị IME che (fix imePadding ChangesParts); checklist chưa có route trong menu (fix ViewersEntries + caps checklist). Build lại + unit test đang chạy.
