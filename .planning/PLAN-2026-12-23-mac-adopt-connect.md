# PLAN mac: Mở trong Orrery, Kết nối tối giản, boot (2026-12-23)

Nguồn việc: `HANDOFF-2026-12-23-1400-mac.md` mục 2 và 3. Commit từng gói vào `master` được phép; push chờ chủ nhân. Build / test mac được phép theo handoff.

| Gói | Nội dung | Model | Cây | Phụ thuộc |
|---|---|---|---|---|
| A1 | Mở trong Orrery (3a) | sonnet | chính | không |
| A2 | Trang Kết nối, sheet ghép, Telegram 3 bước (3b) | sonnet | worktree `Orrery-mac-a2` | không |
| A3 | Danh tính Real cho bản Release (đang dùng dev: 4427, `ccm-native-dev`), `migrate_bridges`, nhập prefs 4.1 (mục 2.5, 2.6) | opus, chạm dữ liệu user | chính | A1 |
| A4 | Core tuỳ chọn: hoàn tác wt-take, checkpoint so worktree, notes `expectedMtime` (3c) | sonnet | worktree | A2 |
| A5 | Review cuối, test cả bộ, e2e QA, index, handoff | main | chính | tất cả |

Hot file: `Localizable.xcstrings` (mỗi agent thêm key ở cây mình, main gộp theo key), `.code_index/_meta.md`, `lookup-native-mac.md` (main), `Router/AppModel.swift` (không thêm).
Max 2 agent, 1 build mỗi cây.

## Lệnh chủ nhân và nhật ký

- 23/12, chủ nhân: "làm liên tục cho xong hết phần mac". Xong gói nào nghiệm thu, commit, giao gói kế ngay, không hỏi lại. Push vẫn chờ chủ nhân bảo.
- [x] Merge `origin/master` (`fcbff964`). Test core trên mac 1544 pass, 0 fail (`layer-rules`, `core-procs`, `host-core`, `ffi-swift`). `mac-core.mjs` build lại xong.
- [x] A1 giao sonnet, cây chính. Báo cáo: `wp/MAC-A1-report.md`.
- [x] A2 giao sonnet, worktree `/Users/jin/work/web/Orrery-mac-a2`, nhánh `wp/mac-a2`. Báo cáo: `wp/MAC-A2-report.md` trong worktree đó.
- [x] A3 `217e0e15d`, A4 và A2 gộp ở `516c53bb6`, A6 (Keychain, lỗi review) `48d6d8209`, A5 xong: 2504 test, e2e 14 đạt, dmg arm64 + x64. Chi tiết: `HANDOFF-2026-12-23-1550-mac.md`.
- 23/12, chủ nhân: "chú ý bộ nhớ máy". Trước mỗi lần giao gói / build lớn: kiểm RAM trống, swap, ổ đĩa. RAM trống dưới 20% thì chỉ chạy 1 agent, không build song song. Gói A2 / A4 xong thì xoá worktree cùng `.build` của nó. Ổ đĩa dưới 200 GB thì dừng build và báo.
