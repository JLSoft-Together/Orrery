# HANDOFF: Orrery native mac (2026-12-17)

Đọc file này là làm tiếp được. Trả lời tiếng Việt, gọi "chủ nhân", xưng "con", viết ngắn. File này thay `archive/HANDOFF-2026-12-16-1748.md`.
Nhật ký: `.planning/PROGRESS.md` (cuối file mới nhất). Trạng thái WP: `.planning/native-ui/wp-status.json`. Quyết định: `.planning/native-ui/DECISIONS.md`. Report: `.planning/native-ui/wp/MAC-*-report.md`.

## 1. Đang ở đâu
- Chủ nhân chốt 16/12: làm xong mac trước; win + Compose Android làm sau trên máy Windows. Manager max 6 agent, thực tế giữ 3 gói mac chạy cùng lúc (nhiều hơn thì build chung vỡ chéo + CodeSign tranh chấp).
- 20 commit từ af618604; đã push tới 4615fe18; còn 10 commit chưa push (push cần chủ nhân nói mỗi lần).
- Lúc viết còn chạy 2 agent: MAC-WIRE-LOG (Log vào Router + mac ghi `ccm.workspace.panes` để `ws_wake` có tác dụng; file mới `WorkspaceMirrorWriter.swift`), MAC-P4.10-11b (board MON-005/006/016/021/024/026/027, được dặn re-record scene orbit). Report sẽ ở `.planning/native-ui/wp/MAC-WIRE-LOG-report.md`, `MAC-P4.10-11b-report.md`.

## 2. Đã làm (commit)
- core-vm Files p2 490d3408; Settings pages ccaab9a0; board p1 65158a21; rail + chrome 38945f5f; SwiftTerm 03.10M-a c9b91db0; Inbox ba5b6e6c; canvas 316ab4eb; Appearance/Update/Shortcuts b872766d; terminal input 03.10M-b 4615fe18; DiffView 733c8a12; Usage/History 7b9928c3; MAC-WIRE d9758e7c; ThemeStore fix 1d6e5243; Log git 2d724623; history in-process + ws_wake de65e5a6; Devices 09bf9755; Jump e4814ce9; scene snapshots 86e1cb6d.
- wp-next thêm `--no-lag`; 12 WP webview đánh skip; PHD-013 trùng đổi PHD-015.

## 3. Việc tiếp
1. Nhận report 2 agent đang chạy, soát, commit từng gói (cách commit file dùng chung bên dưới).
2. `node scripts/wp-next.mjs --machine mac --no-lag`, giao tiếp 3 gói một lượt. Ứng viên: P5.13 (cần P5.12 done: làm nốt CAN-008/009/010, DRP-010/011, LAY-006, Alt+mũi tên), P7.9 ChangesPane (cần P7.7 done: F7, comment Split), WP-04.12 a11y, 03.10M-b nợ (paste ảnh, cursor link, pause pane ẩn cần gom hidden phía Rust SPEC-03 4.2), P11.9 nợ (timeline, prompt search, away, Resume nối Router), tiêm clock cho Usage/History để có snapshot.
3. `AppModel.swift` 301 dòng (de65e5a6 thêm `paneWake`): đưa về ≤ 300.
4. Chạy `npm run qa -- --no-e2e` khi không còn agent.
Chờ chủ nhân:
- (a) Duyệt ảnh: 66 baseline `apps/mac/Tests/SceneSnapshotTests/baseline/`, `git.diff.inline`, `git.log`, các ảnh C32 dialog Settings / Appearance / toast tip.
- (b) Push 10 commit.
- (c) Mục treo cũ handoff 16/12: ratchet qa-remote, build QA win, LFS (baseline mac 6,6 MB chưa cần), đo release S7, khoá updater, G3 tay.

## 4. Quyết định và ràng buộc
- Chủ nhân chốt: không thêm crate YAML cho `parse_json_tree`; mac trước; các chốt 16/12 cũ vẫn giữ (TextKit 1, theme next 12/8, Capsule, `kit.segmented.*`).
- Commit: "xong gói nào commit gói đó" đã cho phép. Không push nếu chưa được bảo lần đó. Không trailer.
- File dùng chung giữa gói (`ffi-swift/src/lib.rs`, `RootView.swift`, `KeyMonitor.swift`, `Icon.swift`): stage đúng phần của gói bằng cách dựng file từ `git show HEAD:<path>` + thay đổi của gói trong scratchpad rồi `git hash-object -w` + `git update-index --cacheinfo`; commit bằng `git commit` (không `-- paths` cho file đã stage tay). `Localizable.xcstrings`: kiểm `JSON.parse` rồi commit cả file.
- Agent được dặn: không comment, không sửa core-vm (ffi file mới), AppModel.swift không thêm dòng, chờ khi build vỡ ở file agent khác, không file test debug Zz*.
- Hook giới hạn đọc ảnh (5 ảnh / 10 phút) và CPU 90%: chờ, không ép.

## 5. File cần đọc lại
1. `.planning/native-ui/wp-status.json`, `node scripts/wp-next.mjs --machine mac --no-lag`
2. Report `.planning/native-ui/wp/MAC-*-report.md`, `HOST-HISTORY-WAKE-report.md`
3. `.code_index/lookup-native.md`, `mac-*.md`
