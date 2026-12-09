# ANSWERS applied A: áp `ANSWERS-R3.md` vào PLAN, DECISIONS, SPEC-00 đến SPEC-04 (09/12/2026)

Phạm vi: `PLAN-native-ui.md`, `DECISIONS.md`, `SPEC-00-architecture.md`, `SPEC-01-host-core.md`, `SPEC-02-ui-api-core-vm.md`, `SPEC-03-terminal.md`, `SPEC-04-design-system.md`. SPEC-05, 06, 07, 08a, 08b, 09, 10, EXECUTION do agent khác áp.

| Câu | Áp ở đâu | Ghi chú |
|---|---|---|
| C1 `themes` | PLAN mục 1; SPEC-02 B7; SPEC-04 mục 0, WP-04.1, Q1 đóng; DECISIONS C3 | 22 + 4 alias |
| C2 `legacyShape` | SPEC-04 mục 0, 1.4 (nhóm `shape` + ví dụ schema), 1.5 (nguyên tắc mới + bảng hình nguồn CSS classic `style.css:95-97`, `:275-287`, ghi đè `themes.css`), 1.8 (`Shape`, `fn shape`), rủi ro, Q2 đóng, **WP-04.14 mới** (P3, `win, mac`, snapshot 15 theme cũ x 2 nền tảng); SPEC-02 B7; PLAN mục 1, 9 | Component không rẽ nhánh theo id theme, chỉ đọc `Shape` |
| C3 `preview` | PLAN mục 1, 2, 4 (P9); SPEC-00 mục 2, 2.5 (webview); SPEC-02 bảng domain; SPEC-04 mục 1.2 | Port native |
| C6 `toastReply` | SPEC-01: `Notice.reply`, `NoticeReply`, `NoticeReplyEvent`, `HostCore::notice_reply`, mục 13.1 mới, D1, **WP-01.19 mới** (P4.0, test L0 + vitest + E2E `notice-reply`), mục 9; SPEC-00 façade `notice_reply`, bảng ngoại lệ (10 ngoại lệ); SPEC-02 `derive::inbox_answer` (WP-02.8); PLAN mục 1 | Cùng hàm `send_text` với nút Send của Inbox (tới P5 qua page `useInboxAnswerStore.sendText`, từ P5 qua `WorkspaceService`); chữ + Enter; không log, không secret-mask |
| C7 `sleep` | SPEC-03 mục 2.2 | SPEC-03 không có phần reattach sau wake; ghi rõ không tự gắn lại |
| C8 `gpui` | PLAN mục 5; DECISIONS V1-1 | Bỏ nhãn chờ |
| C9 `editor` | PLAN mục 1, 2, 4 (P6, P11, P12), 5 (S7 chỉ TextKit 2); SPEC-00; SPEC-04 (editor mac, WP-04.13, rủi ro); DECISIONS C8, V1-2, V1-3 | Webview lâu dài chỉ còn Browser pane; fallback strangler giữ tạm |
| C11 `ram` | PLAN mục 1, 6 (G12); SPEC-03 mục 2.4; DECISIONS C15 | |
| C12, C13 | PLAN mục 3, 4, 6 (G5); DECISIONS C12 | Sau G5 dừng Preview |
| C17, C18 | PLAN mục 1, 4; SPEC-00 bảng crate (`host-core` update, `apps/mac`); SPEC-04 mục i18n mac; DECISIONS C14 | Mac updater tự viết, không Sparkle, ký ad-hoc; Windows không ký |
| C20, C29, C32 | PLAN mục 6, 7; SPEC-03, SPEC-04 cột "xong khi"; DECISIONS C16 | |
| C21 `vault` | PLAN mục 8 | Phát hành 4.1.x kế tiếp |
| C23 `crossAttach` | PLAN mục 2; SPEC-00 mục 2.4 bước 3, câu 8 đóng; SPEC-01 WP-01.17 (bước 5, test `adopt_refuses_other_channel`); SPEC-03 mục 2.2 | Không gắn chéo kênh; đóng terminal cũ, khôi phục `--resume` |
| C24 `shareMode` | SPEC-01 D7 | |
| C31 `agentBuild` | PLAN mục 4, 6; cột "xong khi" + quy tắc chung SPEC-01, 02, 03, 04 (mọi "theo `agentBuild`" thay bằng R3 C31) | Không còn nhánh "không cho thì dừng" |
| C33, C34 | PLAN mục 4 (P9, lệch max 1 phase); DECISIONS C17, V1-4 | |
| C4, C5, C14, C15, C16, C19, C25 đến C28, C30 | DECISIONS cột "Chốt R3" / đoạn ngoài bảng | Spec 05 đến 10 do agent khác |
| C10 / C22 | **Chưa áp**: nhãn `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]` ở PLAN mục 1, 2, 5 (S8, bảng spike, G0), 6 (G1, G5), 8, 11; SPEC-00 A4, mục 2.4, 9, env `CCM_PTY_GRACE`, rủi ro, câu 6, 9; SPEC-01 mục 1, WP-01.S8, WP-01.17, rủi ro; SPEC-03 mục 2.2, WP-03.2, rủi ro; DECISIONS | Không xoá S8, WP-01.S8, WP-01.17, `CCM_PTY_GRACE` |

PLAN mục 11 chỉ còn C10 / C22. DECISIONS thêm cột "Chốt R3". Mỗi file thêm dòng "Áp trả lời R3, 09/12/2026" ở `## Lịch sử sửa`.

`node scripts/wp-index.mjs --quiet`: 269 WP; 0 lỗi trong 7 file trên. Còn 2 `missing_ref` ở file ngoài phạm vi (SPEC-07:656 `WP-07.11`, SPEC-08b:438 `WP-08.P9.7a`), do agent khác đang sửa.
