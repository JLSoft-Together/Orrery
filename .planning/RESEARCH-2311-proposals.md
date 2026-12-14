# RESEARCH 23/11: 7 đề xuất (nhánh `feat/new_feat_2311`)

Trang chọn: `.planning/wireframes/v111-proposals.html` (offline, Làm / Để sau / Bỏ + Chép lựa chọn).

Đã loại trùng: 12 mục v109 (đã release 4.0.9), v104, `proposals.json` #1-#7, `IDEAS-*`. Kiểm là **có sẵn**: Board session, Inbox, stuck alert (`ccm.notify.stuck`), limit resume, prompt queue, plan board, notes, giữ / bỏ hunk (`TurnReview.vue`), ConflictView, blame, gửi lỗi build cho agent (`run.ts:498 sendErrorToAgent`), so sánh / merge worktree (`core-desk/src/preview/worktrees.rs`), DevTools Browser pane, Usage + forecast 5 giờ.

Nguyên tắc: không gọi LLM, không gửi prompt (chỉ prefill), local. Tham khảo: Conductor (checks, todos, archive), Vibe Kanban (setup / cleanup script, preview inspector), Claude Code desktop (CI status), Zed.

| ID | Đề xuất | Công sức | Chỗ chạm chính |
|---|---|---|---|
| G1 | Tạo PR + trạng thái CI (GitHub API bằng PAT đã có v58), job lỗi xem tail log, "Gửi lỗi cho agent" prefill. Chỉ hỏi CI khi nhánh có run đang chạy, dừng khi xong, không polling nền | M-L | `core-desk/src/github/api.rs`, Git Log / Changes, rail chấm CI |
| G2 | Worktree: `.orrery/worktree.json` (`copy: [".env*"]`, `setup`, `cleanup`); merge xong hỏi xoá worktree + nhánh (native confirm) | S-M | `preview/worktrees.rs`, `ipc_wt.rs`, `WorktreeMenu` |
| G3 | Checklist trước merge theo worktree: script check (vd `npm run qa`) + việc tay; agent thêm qua MCP `todo_add`; Merge báo "còn N việc" (không chặn cứng) | S | MCP `orrery`, merge dialog |
| G4 | Commit ↔ session: map local (thời điểm commit + file khớp `turnEdits`), chip agent trong Git Log, bấm mở Chat view đúng lượt. Không thêm trailer vào commit | M | `stores/turnEdits.ts`, `log/LogPane.vue`, Chat view |
| W1 | Nhận URL dev server trong output terminal (`Local: http://localhost:N`), chip trên header pane mở Browser pane split | S | `core-pty` hoặc `TermPane.vue`, `stores/workspace.ts` |
| W2 | Browser pane: chế độ chọn phần tử, lấy selector + text + file component (dev build có `__file`), crop ảnh vào attachments, prefill agent | M | `BrowserPane.vue`, shell webview inject, attachments |
| S1 | Chat view: Xuất Markdown (che secret bằng `mask.rs`), chép / lưu / Telegram / làm body PR (nối G1) | S | `core-transcript/src/chat`, Chat view |

Rủi ro chính: G1 cần quyền `repo` / `actions:read` của PAT, token không bao giờ ra frontend. G4 map sai khi chủ nhân commit tay cùng file: hiện "có thể" khi không chắc. W2 chỉ chạy với trang localhost.

Thứ tự đề xuất: W1, S1, G2 (S, dùng ngay) → G1, G3 → W2, G4.

## Chủ nhân chốt (23/11)
- Chọn Làm cả 7 mục.
- Commit từng phần (mỗi gói nghiệm thu xong commit file của gói, không push).
- G1 có nút Merge PR trong Orrery: chọn merge / squash / rebase, native confirm trước khi gọi API.
- Chưa code: chủ nhân vẫn đang nghiên cứu, chờ lệnh mới chia gói.
- G1: base = default branch của repo (đổi được), PR thường (không Draft), title = commit cuối, body điền từ S1. CI xong báo: toast + OS notification, Telegram, push điện thoại.
- G2: cấu hình ở file `.orrery/worktree.json` trong repo, có nút tạo từ gợi ý.
- G3: checklist lưu trong data app theo worktree, agent dùng MCP `todo_add` / `todo_done`.
- G4: khớp đủ file = chip đậm; khớp một phần = chip mờ + `?`; không khớp = không hiện.
- W1: lần đầu thấy URL trong tab thì tự mở Browser pane split; sau đó chỉ chip.
- W2: gửi selector + text + URL, ảnh cắt phần tử, file component (khi trang dev có), computed CSS chính.
- S1: prompt + trả lời + tool gộp 1 dòng, cuối bài danh sách file đã sửa.
- G1 merge PR: checkbox xoá nhánh remote bật sẵn, worktree thì nối sang G2 hỏi dọn. CI theo dõi cả khi app ở nền: 30s/lần, max 60 phút, chỉ nhánh push / PR từ Orrery.
- G2 setup chạy trong pane shell mới của tab worktree.
- G3 script check chỉ chạy khi bấm nút.
- Đính chính: W2 picker đã có (`BrowserPane.vue:311`, `agentHandoff.ts:121`), W2 = nâng cấp. G2 copy `.env*` đã có (`apps/shell/src/wtcopy.rs:72`).
