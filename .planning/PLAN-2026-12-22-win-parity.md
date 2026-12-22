# PLAN: win còn thiếu so với mac và core (2026-12-22, chiều)

Chủ nhân: "Làm tiếp phần win". Soát bằng cách so `ui-api/src/channels.tsv` với channel gọi trong `apps/win/src` và `apps/mac/Sources`, không dựa vào các dòng cũ của `GAP-win-native.md`.

## Gói

| WP | Nội dung | Vùng file | i18n | Model | Review | Trạng thái |
|---|---|---|---|---|---|---|
| X1 | Devices: xem DB (`appdata-db-*`), xem / sửa / khôi phục prefs (`appdata-prefs-*`), alias, tìm máy trong mạng, nối nhiều máy, ngắt, chuyển Wi-Fi, bỏ máy, tự nối, mở app, xoá dữ liệu app, huỷ / bỏ bản quay | `features/devices/` | `x1` | sonnet | opus | XONG |
| X2 | History: tìm prompt toàn lịch sử, timeline, mục chưa dùng, feed session đã kết thúc, xuất CSV recap | `features/history/` | `x2` | sonnet | sonnet | XONG |
| X3 | Disk: Organize thêm / bỏ nguồn, sửa rules, junk; Agent data strip / move / undo / xoá bản gốc / bỏ / huỷ | `features/disk/` | `x3` | sonnet | opus | XONG |
| X4 | Lịch sử lệnh của terminal (`cmdhist-*`, có guard), chip phiên bản CLI (`cli-versions`), các phím còn NO_OP | `features/workspace/`, `term/`, `features/statusbar/`, `app/keymap_cmd.rs` | `x4` | sonnet | sonnet | XONG |
| X5 | So hai đoạn chữ, so hai agent / giữ bên nào (`wt-compare`, `wt-file-diff`, `wt-take`), checkpoint hunk so với cây làm việc | `features/changes/`, `features/worktree/`, `features/agent/` | `x5` | sonnet | opus | XONG |
| X6 | Run: nhập config (`run-config-import`), giả lập (`run-emulators`, `run-launch-emulator`), Build check / lịch sử / so bản build (`build-*`), `apk-compare` | `features/run/` | `x6` | sonnet | sonnet | GIAO |

## Chốt

- Mac có rồi thì hành vi, câu chữ và số confirm theo mac. Mac chưa có thì theo UI Vue cũ (git history) và core.
- Mỗi thao tác xoá / ghi đè chỉ hỏi 1 confirm. Core đã hỏi thì app không hỏi lại.
- Không đổi hợp đồng channel của core nếu không bắt buộc. Core có sẵn kênh thì dùng, thiếu thì ghi vào báo cáo.
- Ngoài phạm vi: Browser pane, Console, QA panel (`qa-*`), DeepSeek, Office 3D.

## Chạy nhẹ máy (chủ nhân 22/12: build nặng máy)

- Mỗi lúc 1 subagent, làm thẳng trong repo chính, không tạo worktree (mỗi worktree là một bộ cache riêng). Mỗi lúc 1 lệnh build, `-j 4`.
- Test win gộp: `tests/suite` (137 file), 19 file riêng vì bật core thật, đổi trạng thái toàn cục, đo hiệu năng hoặc tự thoát tiến trình. `tests/arch.rs` báo lỗi khi có file test chưa khai báo.
- Core debug chỉ giữ số dòng. Cache debug: win 105 GB xuống 8,3 GB, core 76 GB xuống 11 GB.
- Hết đợt, `target/debug` của một app vượt 40 GB thì dọn.

## Không làm được trên mac

G2, G3, G14 (cần máy Windows).

X4 còn NO_OP: `wsSplitDown` (layout win chỉ có cột), `wsBookmark` (chưa có bookmark terminal), `wsAccountNext` (chưa có luồng tiếp tục pane bằng account khác), `wsDropTerm` (chưa có terminal thả xuống).

X5 còn lại: checkpoint so với cây làm việc chưa làm, `ccm:cp-file-diff` bắt buộc `from` và `to` đều là id checkpoint, phải thêm ở core trước.
