# ANSWERS R3 đã áp: agent B (SPEC-05, SPEC-06, SPEC-07, SPEC-10)

Ngày 09/12/2026. Theo `reviews/ANSWERS-R3.md` (C1 đến C34), ngoại lệ #10 ở cuối `docs/core-principle.md`, cột WP chuẩn ở `EXECUTION.md`. Chỉ sửa 4 spec trên và file này. `node scripts/wp-index.mjs --quiet`: 0 lỗi.

## Đã áp

| Câu | SPEC-05 | SPEC-06 | SPEC-07 | SPEC-10 |
|---|---|---|---|---|
| C3 preview native | | mục 6.1 bỏ `widgets.html` | W12, mục 1, 4.1, 4.2, 4.6, 4.7, 4.8, 6.1 (bỏ `keep_web`), 6.3, mục 7 chỉ còn Browser pane là webview lâu dài, 7.2 port native (08b P9 phương án B), bỏ gói "Entry widget" (id cũ 07.11), WP-07.14 | 5.1 WebView2, 6.1, 6.2 |
| C6 reply trên toast | mục 0.4, 4.2 (`<input>` + Send, COM activator `INotificationActivationCallback`, CLSID, đường `WorkspaceService` như Send Inbox, chữ + Enter, từ chối khi pane đóng, không log chữ), 8.1 `ToastActivatorCLSID`, S4 kịch bản 9, WP-05.1, WP-05.7, Q4 | mục 5.4 (`UNTextInputNotificationAction`, nhận `userText`, cùng đường, test), WP-06.9 | | mục 8 (`core-principle.md` có ngoại lệ #10) |
| C7 không reattach sau wake | mục 4.7, S4 kịch bản 8, WP-05.8, Q2 | F7, mục 5.9, WP-06.10, Q4 | | |
| C8 pin gpui | mục 0.1, Q1 | | | |
| C9 TextKit 2, native hết | | F9, mục 7.3 (S7 chỉ đo TextKit 2), WP-06.S7, R10, Q2 | 7.3 treemap / sunburst port native (08b P11) | |
| C11 RAM | đầu file, Q10 | mục 7.5, Q5 | | |
| C13 dừng Preview sau G5 | mục 8.2, CI | mục 9.4 | 4.7, 6.1, WP-07.13, Q2 (`forceWeb` chỉ build debug) | mục 0, bảng 1, 5.4, 5.7 viết lại (Preview cuối, gợi ý gỡ, login item trỏ lại), 6, 7, WP-10.10, 10.11, Q4 |
| C14, C15, C16, C19, C28 bỏ nhãn chờ | Q3 | F4, mục 5.5, 9.4, Q3, Q6, Q12 | mục 2.4, Q3 | bảng 1, 2.1, 3.5, 5.6 (45 ngày), mục 7 (không tự hạ cấp), Q3, Q7, Q9, Q10, Q14 |
| C17 không ký Windows | mục 0.5, 8.1 (`sign_command` bỏ, hướng dẫn SmartScreen), 8.3, CI, R9, Q5 | | | F3, 5.1 (bỏ Azure Trusted Signing, hướng dẫn, test VM), WP-10.5, rủi ro, Q1 |
| C18 không Apple Developer | | F1 đến F5, M5, mục 1.3 (bỏ Sparkle, `CODE_SIGN_IDENTITY "-"`), 3.1, 3.3, 5.1, mục 9 viết lại (ad-hoc, không notarize, Gatekeeper lần đầu, Keychain hỏi lại + test, updater tự viết port `update_host.rs`), R1, R5, Q1 | | mục 0, F4, F9, 2.2, 2.3, 4.3 (test Keychain N lên N+1), 5.3 viết lại, 5.4 bỏ appcast, 5.6, mục 8, WP-10.7, WP-10.8 (thành updater tự viết), rủi ro, Q2 |
| C20 `--os-input` chạy đêm | mục 7.1 | mục 8.1 | | |
| C21 vault | | | | mục 4.3 (4.1.x kế tiếp, commit `41545980`) |
| C23 không gắn chéo | mục 4.7a, Q12 | mục 3.5, Q11 | | mục 3.1 (`cross_channel_never_attaches`), Q12 |
| C30 fixtures | | | | WP-10.9 |
| C31 agent tự build | mục 10 | mục 1.4, 10.1 | mục 9 | mục 9 |
| C34 lệch max 1 phase | | | mục 9 | mục 9, Q8 |
| C10 / C22 mâu thuẫn | giữ phần giữ session, nhãn `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]` mục 4.7a, Q9, Q11 | mục 3.5, Q8, Q10 | | mục 3.2, Q13, Q15 |

## Cần main biết

1. **Notification mac khi ký ad-hoc (C6 + C18):** `docs/claude-code-integration.md` (mục native notifications) ghi app ad-hoc `dev.ccm.monitor` bị từ chối notification (`UNErrorDomain error 1`). Nếu `UNUserNotificationCenter` của app native ad-hoc cũng bị chặn thì reply trên notification mac không làm được. SPEC-06 WP-06.9 đo trước trên macOS 15 sạch; không được thì mac giữ Dock nảy + badge, báo chủ nhân.
2. **Keychain hỏi lại sau mỗi update mac (C18):** chữ ký ad-hoc theo cdhash nên mỗi bản mới hỏi mật khẩu. Đã ghi test (SPEC-10 mục 4.3, WP-10.4, WP-10.7) và hướng dẫn "Always Allow" trong release notes.
3. **Gatekeeper macOS 15:** chuột phải > Open có thể không còn bỏ qua được; hướng dẫn thêm System Settings > Privacy & Security > "Open Anyway" và lệnh `xattr`.
4. **Updater mac:** đề xuất kiểm thêm chữ ký Ed25519 (cùng định dạng khoá cargo-packager-updater) ngoài SHA-256, vì không có notarize. Feed mac chuyển sang `latest.json` (mục `darwin-*`), bỏ appcast.
5. **Spec ngoài phạm vi còn trỏ cái đã bỏ:** SPEC-08b WP-08.P9.7a (phương án A, phụ thuộc 07.11), WP-08.P11.7 (treemap qua webview, phụ thuộc 07.11, `keep_web`); `wp.json` / `WP-INDEX.md` do script sinh lại.
