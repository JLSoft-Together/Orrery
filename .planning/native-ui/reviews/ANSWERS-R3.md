# ANSWERS R3: chủ nhân trả lời 34 câu trang r3 (09/12/2026)

Chuẩn bắt buộc cho lượt áp. Câu nào khác mặc định đề xuất thì **in đậm** cột "Hệ quả".

| # | id | Chốt | Hệ quả cho spec |
|---|---|---|---|
| C1 | themes | 22 theme thật + 4 tên cũ trỏ về | Như đề xuất |
| C2 | legacyShape | **Áp màu + hình** | **SPEC-04: 15 theme cũ mang cả hình dáng (bo góc, mật độ, khoảng cách, viền) lên khung next; token schema có nhóm shape theo theme; thêm WP + test snapshot mỗi theme cũ** |
| C3 | preview | **Port native** Layout / Drawable / Flutter preview | **SPEC-07 bỏ 3 webview này; 08b P9 chọn phương án B (07a/07b chỉ còn B); ngân sách RAM bỏ phần webview preview** |
| C4 | rename | **Sửa trực tiếp trên card** | **08a: đổi tên bấm tên trên card Monitor / rail, ghi chú qua menu chuột phải; bỏ Sheet chi tiết** |
| C5 | settings | 10 trang, cửa sổ riêng 1040x760 cả 2 nền tảng | Như đề xuất |
| C6 | toastReply | **Thêm ô gõ chữ** trả lời trên toast | **Ngoại lệ mới #10 vào `docs/core-principle.md` + CLAUDE.md (main làm); SPEC-05 (toast WinRT có input), SPEC-06 (UNTextInputNotificationAction), SPEC-01 (đường gửi chữ vào pane), 08a NTF, SPEC-09 test; chữ gõ vào pane: có Enter (submit) theo đúng ngoại lệ; secret-mask không áp cho chữ user gõ** |
| C7 | sleep | **Không** tự gắn lại terminal sau sleep / wake | **Bỏ phần reattach sau wake ở SPEC-06 / 05 / 03** |
| C8 | gpui | Pin cặp gpui-kit 0.13.0 + gpui-pre 0.3.16 | Như đề xuất, bỏ [chờ] |
| C9 | editor | **Tự viết trên TextKit 2**; ghi chú: "làm native hết, macOS dùng Swift để code" | **Bỏ STTextView, spike S7 chỉ còn TextKit 2; "native hết": Disk treemap / sunburst cũng port native (SPEC-07 chỉ còn Browser pane là webview lâu dài); webview fallback strangler vẫn giữ tạm theo V1-2** |
| C10 | grace | Không giữ | **chờ chủ nhân chốt mâu thuẫn với C22** (đã hỏi Telegram) |
| C11 | ram | Process app (host + UI) ≤ 350 MB | Như đề xuất |
| C12 | switch | Giữ G5 | Như đề xuất |
| C13 | previewAfter | **Dừng Preview** sau khi thay bản chính | **SPEC-10: sau G5 bỏ kênh Preview, P6 đến P11 phát thẳng bản chính** |
| C14 | bundle | Riêng `dev.ccm.monitor.preview` | Như đề xuất |
| C15 | upgrade | Bắt buộc qua 4.2, chờ 45 ngày | Như đề xuất |
| C16 | downgrade | Không tự động, hướng dẫn + bản 4.2 trên Releases | Như đề xuất |
| C17 | winsign | **Không ký** | **SPEC-05 / 10: bỏ Azure Trusted Signing; ghi cảnh báo SmartScreen; updater kiểm chữ ký cargo-packager-updater (khoá riêng, không phải Authenticode) vẫn giữ** |
| C18 | apple | **Không đăng ký** Apple Developer | **SPEC-06 / 10: giữ ký ad-hoc, không notarize; Sparkle 2 không dùng được chuẩn → giữ updater tự viết hiện tại (`update_host.rs`, ditto + xoá quarantine) cho mac; rủi ro Keychain hỏi lại mỗi lần đổi chữ ký ad-hoc phải có test + hướng dẫn; Gatekeeper lần đầu mở bằng chuột phải** |
| C19 | feed | GitHub Releases | Như đề xuất |
| C20 | osinput | **Ban đêm theo lịch** | **SPEC-09: E2E `--os-input` chạy theo lịch đêm (máy bật, không dùng), không chạy ban ngày** |
| C21 | vault | Ngay 4.1.x tiếp theo | Đã sửa (commit 41545980); SPEC-10 ghi phát hành trong 4.1.x kế tiếp |
| C22 | forceQuit | Coi như crash, giữ terminal | **chờ chủ nhân chốt mâu thuẫn với C10** |
| C23 | crossAttach | **Đóng hết terminal cũ, khôi phục bằng `--resume`** | **Không gắn chéo kênh; bỏ yêu cầu giao thức chung giữa Preview / bản chính cho PTY** |
| C24 | shareMode | Giữ như 4.1.x ở G4 | Như đề xuất |
| C25 | e2eAgent | Không | Như đề xuất |
| C26 | accountChip | **Thêm chip tài khoản ở footer / rail** | **08a P4 thêm dòng parity chip tài khoản (đổi 1 chạm), dùng logic accounts của P10 kéo sớm hoặc chip mở menu đổi tài khoản** |
| C27 | inboxChip | Đầu Monitor + chân rail | Như đề xuất |
| C28 | loginItem | Mục trỏ sang Preview, Settings ghi rõ | Như đề xuất |
| C29 | machines | Có đủ | Như đề xuất |
| C30 | fixtures | Chỉ giữ trên máy, test đọc đường dẫn ngoài repo | Như đề xuất |
| C31 | agentBuild | **Cho phép riêng dự án này** | **Mọi WP: agent tự build debug / QA + chạy E2E nhóm của WP trong giới hạn 90% CPU/RAM; ghi vào `.jin/config.json` (main làm)** |
| C32 | snapshotApprove | **Duyệt từng màn khi xong** | **SPEC-09: mỗi màn native xong thì gửi ảnh duyệt (trang / Telegram), không gom theo cổng** |
| C33 | buildCleanPhase | Dời lên P9 cùng Run | Như đề xuất |
| C34 | gateSplit | Lệch max 1 phase | Như đề xuất |

## Chốt C10 / C22 (09/12/2026)

Chủ nhân: **"PTY: không giữ terminal khi crash lẫn khi buộc thoát (bỏ chế độ giữ session)"**. Hệ quả: bỏ spike S8, WP-01.S8, phần grace / adopt của WP-01.17 (`CCM_PTY_GRACE`, `pty-session.json` token cho reattach, `adopt_refuses_other_channel`); PTY server chết theo app như bản Tauri hiện tại (stdin EOF thì đóng mọi PTY). Mở lại app khôi phục bằng `--resume` như 4.1.x. G0 bỏ điều kiện S8. Mọi nhãn `[chờ chủ nhân: C10/C22 ...]` gỡ.
