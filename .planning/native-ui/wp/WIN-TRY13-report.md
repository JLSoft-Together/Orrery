# WIN-TRY13 báo cáo: tự bấm thử app Windows native thật

Ngày 2026-12-18, subagent QA (sonnet). Bản thử: master `dbb253b3`, `orrery-win.exe` debug, build `--features e2e` (38 phút 45 giây, `-j 4`, BelowNormal), trong worktree tạm đã dọn. Không sửa code, không commit.

## Kết quả

28 bước ĐẠT, 5 LỖI (1 MED nặng, 1 MED, 3 LOW), 8 mục CHƯA KIỂM.

## Cách ly (đã chứng minh trước khi bấm)

- Môi trường riêng dưới `D:\work\_try13\run`: `TEMP/TMP`, `HOME`, `USERPROFILE`, `LOCALAPPDATA`, `APPDATA`, `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `CCM_DATA_DIR` (trong TEMP, có marker sandbox), `ORRERY_WIN_PREFS_DIR`, `ORRERY_WIN_CACHE_DIR`, `CCM_KEYRING_SERVICE=Orrery Try13`, `CCM_PORT=0`, `CCM_REMOTE_PORT=0`, `CCM_UPDATE_FEED=http://127.0.0.1:9/feed.json`, `ORRERY_WIN_PROTOCOL=0`, `CCM_CODEX=0`, `CCM_DEEPSEEK=0`.
- Log của app: collector chỉ theo dõi `run\home\.claude`, data dir `run\tmp\data`; cổng nghe là cổng ngẫu nhiên (54879, 54880, 54886...), không có cổng 4317 / 4320 / 4419 / 4437 / 4427 của PID thử.
- Snapshot trước / sau (`.jin/try13/evidence/snap-before.txt`, `snap-after2.txt`): registry `orrery`, `agent-monitor`, `Run` không đổi; `%LOCALAPPDATA%\ccm` giữ nguyên 863 file (chỉ file statusline của chính phiên QA này đổi mtime); không tạo `ccm-native-win-dev`, `orrery-win`. Duy nhất app thử tự thêm khoá `HKCU\Software\Classes\AppUserModelId\dev.ccm.orrery.shell.dev` (`set_app_id` luôn ghi, `ORRERY_WIN_PROTOCOL=0` không tắt được); con đã xoá khoá này, kiểm lại bằng snapshot.
- Build debug: `register_protocol` / `register_agent` / `heal_autostart` đều tắt (release-only), vẫn đặt `ORRERY_WIN_PROTOCOL=0`. Không bật "Open at login", không bấm "Open in external editor", không bấm link web.
- Chỉ kill / quit đúng PID thử (19424, 26076, 1356), toàn bộ qua `app quit` của bridge.

## Cách điều khiển (và giới hạn)

- Bridge e2e (WebSocket trong tiến trình, `apps/e2e-native`): phím, `click` theo node có `mark`, `screenshot`, `metrics`, `vm`.
- Chuột vào đúng HWND của PID thử bằng `PostMessage` (không cần foreground; foreground lúc đó đang bị hộp Windows Firewall hệ thống giữ). Kéo chọn chữ và gõ Unicode thật dùng `SendInput` sau khi cửa sổ thử ở trước và chủ nhân không thao tác (kiểm `GetLastInputInfo`). Hộp xác nhận native (TaskDialog) bấm bằng `BM_CLICK`.
- Hook giới hạn ảnh (60 ảnh / phiên) đã chạm trần giữa chừng: từ đó đọc chữ + toạ độ bằng OCR Windows (`ocr.ps1`) và đo pixel. Ảnh sheet trong `.jin/try13/shots/`.
- Script: `.jin/try13/{os.ps1,ctl.mjs,lib.mjs,launch.mjs,mkrepo.mjs,ocr.ps1,dlg.ps1,wins.ps1,snap.ps1,h.sh}`.
- Cảnh báo công cụ (không phải lỗi app): truyền chuỗi UTF-8 qua tham số `pwsh -Steps` từ Git Bash bị đổi sang ANSI (`ế` thành `?`, `ơ` thành `o`), nên lúc đầu tưởng nhập tiếng Việt lỗi; đọc từ file UTF-8 thì đúng.

## Bảng bước

| # | Màn | Bước | Kết quả |
|---|---|---|---|
| 1.1 | Mở app | Từ lúc chạy tới lúc bấm được: `e2e.json` sau 1228 ms (lần đầu, nguội), 677 ms và 1201 ms (lần sau); 2 frame đầu p50 67 ms | ĐẠT |
| 1.2 | Mở app | Rail (Needs you / Orbit / Tasks, Projects), trạng thái "No sessions yet" đúng; với session giả (`demo-fixture`): 3 project, subagent lồng, đếm `terminals 3 / agents 13` | ĐẠT |
| 1.3 | Mở app | Monitor (Orbit): List, lọc Needs you / Running / Idle / Done, hiện session + agent, chuyển page | ĐẠT |
| 1.4 | Mở app | Thanh trạng thái chuyển "Cached, connecting" sang "Live" | ĐẠT |
| 2.1 | Git Log | Ctrl+K gõ "git log" mở được, hiện 7-9 commit thật | ĐẠT |
| 2.2 | Git Log | Cây refs: Local / Remote / Tags, nhóm theo thư mục (feature/, fix/, release/) | ĐẠT |
| 2.3 | Git Log | Fetch: commit mới từ clone khác xuất hiện, banner "Fetched all remotes." | ĐẠT |
| 2.4 | Git Log | Push: xem trước (1 commit, lệnh `git push --porcelain origin <hash>:refs/heads/main`), push lên bare, bare nhận đúng hash | ĐẠT |
| 2.5 | Git Log | Push có token ghp_ không chứa "fake"/"example": chặn "possible secrets: 1. Nothing was pushed. src/deploy.txt, line 1: GitHub token"; Back về xem trước, Push anyway đẩy lên bare | ĐẠT |
| 2.6 | Git Log | Chuỗi chứa "fake" / "example" bị bỏ qua có chủ ý (`secrets.rs` PLACEHOLDERS); push đi thẳng, ghi nhận để main biết | ĐẠT (theo thiết kế) |
| 2.7 | Git Log | Branch mới (tên tiếng Việt `thử/nhánh-mới`), tên có dấu cách bị chặn "No spaces.", Hủy, bỏ chọn checkout | ĐẠT |
| 2.8 | Git Log | Xoá branch: hộp native `-d`, branch chưa merge thì hỏi tiếp `-D`; Hủy giữ nguyên và mở khoá lại nút | ĐẠT |
| 2.9 | Git Log | Stash: Apply (giữ stash), Pop (bỏ stash), Drop (có hộp xác nhận) | ĐẠT |
| 2.10 | Git Log | Update fast-forward, yêu thích, so sánh, tag | CHƯA KIỂM |
| 3.1 | Files | Markdown: tiêu đề, bảng, code; link tương đối mở file đích; link ra ngoài root bị bỏ qua | ĐẠT |
| 3.2 | Files | JSON (Tree / Code), YAML, YAML hỏng báo "Cannot read this file as YAML: illegal placement of indicator at char 10 line 2 column 2" | ĐẠT |
| 3.3 | Files | PNG 256x160 ("256 x 160, 85 KB") và SVG (đếm pixel đỏ = 1852 mẫu, đúng vòng tròn) vẽ đúng | ĐẠT |
| 3.4 | Files | Nhị phân "Binary file, not shown"; file 3,3 MB "File over 2 MB, not shown", rss private 45 MB | ĐẠT |
| 3.5 | Files | Sửa file bên ngoài: viewer tự có dòng mới sau ~3 s | ĐẠT |
| 3.6 | Files | Tắt "Open files in every folder" (ghi `preview-full-access.json`), mở file ngoài quyền: "Cannot open / outside the folders Orrery may read", Cho phép (hộp native) thì mở được | ĐẠT |
| 3.7 | Files | Nút "Forget allowed folders"; mở file trong thư mục tên tiếng Việt; link web; "Open in external editor" | CHƯA KIỂM |
| 4.1 | Changes | Stage hunk, commit (thông điệp tiếng Việt đúng trong `git log`), chặn secret lúc commit staged (hộp "Staged changes look like they hold a secret", Commit anyway), conflict (Take both, Mark resolved, commit merge 2 cha) | ĐẠT |
| 4.2 | Changes | Tự tải lại khi file / index đổi bên ngoài | LỖI (MED, xem dưới) |
| 4.3 | Changes | Chọn chữ Inline và Split: kéo, bấm đúp = từ, bấm ba = dòng, Ctrl+C đúng chuỗi (Split trái / phải riêng từng cột), kéo ra mép dưới tự cuộn (269 dòng Inline, 302 dòng Split) | ĐẠT |
| 4.4 | Changes | Tab Staged khi file đang chọn không có phần staged | LỖI (LOW) |
| 4.5 | Changes | Discard hunk / file, Amend, F7, ghi chú diff, Review với Codex | CHƯA KIỂM |
| 5.1 | Cài đặt | Công tắc thông báo (toast / in-app): `prefs-v1.json` có `ccm.toast.kind.done=1`, `notify.json` có `kinds.done=true` (mtime cùng giây) | ĐẠT |
| 5.2 | Cài đặt | Đóng mở lại app: trạng thái công tắc giữ nguyên (đọc bằng pixel) | ĐẠT |
| 5.3 | Cài đặt | Công tắc quyền file giữ `{"full":false}` qua lần chạy lại | ĐẠT |
| 5.4 | Cài đặt | Ngôn ngữ UI và hộp xác nhận native | LỖI (LOW-MED) |
| 6.1 | Terminal | Gõ tiếng Việt: qua bridge và qua `SendInput` Unicode (kiểu Unikey/EVKey): file echo đúng `Tiếng Việt: ắằẳẵặ ếềểễệ ơờởỡợ đ Đ` | ĐẠT |
| 6.2 | Terminal | Resize cửa sổ 1360x860 / 900x600 / lại, split (Alt+Shift+D), gõ ở pane mới, đóng pane (Ctrl+Shift+W) | ĐẠT |
| 6.3 | Terminal | Bộ gõ TSF thật (Windows Telex IME, preedit) | CHƯA KIỂM |
| 6.4 | Terminal | Breadcrumb / tên tab theo `cd` của cmd.exe | LỖI (LOW) |
| 7.1 | Đóng app | `app quit`: PID thử và conhost + cmd.exe con đều biến mất (2 lần, có shell pane) | ĐẠT |
| 7.2 | Đóng app | Nút X của cửa sổ chính chỉ ẩn (process sống, cửa sổ Settings riêng vẫn hiện) | ĐẠT (theo thiết kế Core) |
| 7.3 | Đóng app | Quit từ menu tray, thông báo "đã ẩn xuống tray" lần đầu | CHƯA KIỂM |
| 8.x | Khác | Ctrl+, mở Settings qua bridge không có tác dụng (mở bằng chuột thì được); Ctrl+A trong ô nhập 1 dòng (tên branch) không chọn hết, gõ tiếp thì nối đuôi | CHƯA KIỂM bằng bàn phím thật (xem LOW-3) |

CHƯA KIỂM còn lại tính chung: Update FF / favorite / compare / tag (2.10), Forget folders / thư mục tên Việt (3.7), discard / amend / F7 (4.5), TSF IME (6.3), tray quit (7.3), Ctrl+, và Ctrl+A bằng bàn phím thật (8.x), tab Phone / Accounts / Open at login trong Cài đặt (có ghi registry hoặc đụng điện thoại), toast OS thật khi session đổi trạng thái.

## Lỗi

### MED-1: Changes không tự tải lại khi git đổi từ bên ngoài

- Tái hiện: mở `--tool=changes:<repo>`, ở ngoài chạy `git add src/secrets.env` (file mới), `git merge fix/loi-nho` (conflict), ghi file mới `watch1.txt`, sửa `moi.txt`. Giữ tab Changes ở trước, chờ tới 12 giây: danh sách vẫn "1 files", tab Staged báo "Nothing is staged." trong lúc `git status` có 5 mục (`UU src/main.rs`...). Bấm nút làm mới (góc phải) thì hiện đủ "5 files / Merge in progress".
- Cũng xảy ra khi tab Changes nằm nền rồi bật lại: không tải lại lúc tab hiện.
- Hậu quả: màn hiển thị trạng thái cũ; có `git_guard` so lại trước khi ghi nên chưa thấy ghi sai, nhưng nút Commit / thông báo gây hiểu nhầm.
- Chỗ nghi: tick của `RepoWatcher` không tới `ChangesView::refresh`: `apps/win/src/features/changes/view.rs:99-107` (spawn nhận tick), `apps/win/src/vm/watch.rs:80-95` (`FsWatcher::watch`, `canonicalize` ra đường dẫn `\\?\D:\...` rồi so với path sự kiện của `notify` ở `relevant()` dòng 48-56). Chưa chứng minh được nguyên nhân (Files viewer dùng watcher của core nên vẫn tự cập nhật). Log: không có dòng lỗi trong `app.log`.
- Ảnh: `.jin/try13/shots/sheet-B-conflict-files-settings.png` (ô 1, sau khi bấm làm mới).

### LOW-1 (5.4): hộp xác nhận native hiện tiếng Việt dù UI là tiếng Anh

- Tái hiện: profile trống, Settings > General > Language = English. Xoá branch, drop stash, hoặc "Allow folder" trong Files: hộp "Warning" có nút "Xóa" / "Hủy", "Cho phép", nội dung "Xóa nhánh ...? Orrery sẽ chạy: git branch -d ...". `notify.json` mặc định `"locale":"vi"`.
- Hậu quả: người dùng chọn English vẫn gặp hộp tiếng Việt ở thao tác nguy hiểm.
- Chỗ nghi: chuỗi hộp sinh ở core `host_core::strings` theo locale của host config, không theo `prefs.locale` của UI.

### LOW-2 (4.4): tab Staged trống không có thông báo

- Tái hiện: Changes, bấm tab Staged khi file đang chọn (README.md) chưa có phần staged: vùng diff hoàn toàn trống, đầu trang ghi "3 files, +0 -0" kèm danh sách vẫn đủ file chưa staged; không có dòng "không có thay đổi staged".
- Ảnh: `.jin/try13/shots/sheet-A-gitlog-changes.png` (ô 1 là Unstaged, trạng thái Staged đo bằng OCR).

### LOW-3 (6.4 và 8.x): vài chỗ nhỏ ở terminal và ô nhập

- Shell pane mở ở HOME THẬT `C:\Users\dauph` dù đã đặt `USERPROFILE` / `HOME` (`features/workspace/view.rs:188` dùng `dirs::home_dir()`): đúng với dùng thật, chỉ cần biết khi cách ly.
- `cd` trong cmd.exe không đổi breadcrumb "Local PC / dauph" và tên tab (tab hiện "C:\Program Files\Git\bin..." dù là cmd.exe): `cmd` không phát OSC 7 / 633; shell integration chỉ có cho shell khác.
- Ctrl+A trong ô nhập 1 dòng (tên branch) qua bridge không chọn hết: cần thử lại bằng bàn phím thật; nếu đúng là lỗi thì ở `apps/win/src/ui/kit/input.rs`.

## Số đo

- Mở app: 1228 ms (nguội) / 677-1201 ms (sau đó) tới khi bridge và cửa sổ sẵn sàng; frame đầu p50 67 ms.
- Bộ nhớ: private 38,7 MB lúc mới mở, 45 MB sau Files / Git Log, 62 MB với 3 session giả + subagent; CPU nhàn rỗi 2-3 %; handles 410-510; threads 20-29.
- Push lên bare 2 lần dưới 4 giây, Fetch dưới 3 giây.

## Ảnh

- `.jin/try13/shots/sheet-A-gitlog-changes.png` (Changes, Git Log, push xem trước, chặn secret).
- `.jin/try13/shots/sheet-B-conflict-files-settings.png` (conflict, Split diff, Files md, Settings notify, Orbit có session giả, terminal split).
- `.jin/try13/shots/sheet-terminal.png` (split, resize, đóng pane).

## Đã dọn

- Worktree `D:\work\_try13\wt` (không có reparse point), `git worktree remove` + `prune`; `D:\work\_try13` (target 38 phút build, run, repo thử, bare, home, logs) xoá hết.
- Khoá registry `AppUserModelId\dev.ccm.orrery.shell.dev` do app thử tạo; clipboard của chủ nhân đã khôi phục (đã đổi tạm khi thử Ctrl+C).
- Không còn process `orrery-win`, `conhost` / `cmd` của app thử, không còn process `demo-fixture`.
- Giữ lại: scripts và ảnh trong `.jin/try13/`, `evidence/` (snapshot, log build). Không commit gì.
