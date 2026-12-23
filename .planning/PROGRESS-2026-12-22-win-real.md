# PROGRESS Windows thật (2026-12-22)

Theo `.planning/HANDOFF-2026-12-22-1745-win.md`. Repo máy này: `F:\work\web\Orrery`.

## W0. Đồng bộ, mốc

- `master` = `origin/master` = `71ca8ce7`. Cây sạch (chỉ có `.jin/qa/`, `apps/web/.vitest/json/output.json` chưa track, không phải của đợt này).
- `package-lock.json` đổi, đã `npm install` (thêm 137 package).
- Stash cũ (`stash@{0..2}`, từ v98 và v1.2.3) để nguyên.
- Cache: `apps\core\target` 133 GB (debug 131 GB) đã `cargo clean --profile dev`; `apps\win\target` 26,7 GB giữ.
- Cache worktree cũ đã xoá theo lệnh chủ nhân (17 GB): `Orrery-rel` core + shell target, `.claude/worktrees/agent-a52c2ed638eec1385` shell target. Worktree vẫn giữ.
- Ổ F còn trống 302 GB sau khi dọn.

## W1. Test `apps/core` (ĐẠT)

- Cả bộ: 4656 pass, 0 fail, 20 ignored (ignore có sẵn từ trước). Log `.jin/logs/w1-core-test*.txt`.
- `core-desk` `worktrees_take_tests.rs`: repo tạm bị `core.autocrlf=true` của Windows đổi `\n` thành `\r\n`, tắt autocrlf trong repo tạm.
- `ui-api` `contract_host.rs`: `diskmap-fastscan {"drive":"C"}` trên Windows chạy quét MFT thật, host ra `started`, typed ra `busy`. Windows dùng ổ không hợp lệ để hai bên cùng `unsupported`. Nhánh MFT hợp lệ chỉ được phủ ở `core-disk` `mft_pipe`.
- `ffi-swift` không lỗi trên Windows.

## W2. Test + clippy `apps/win` (ĐẠT)

- 2571 pass, 0 fail, 2 ignored; clippy `-D warnings` sạch. `perf_orbit` xanh (3 test, 1,35 s). Log `.jin/logs/w2-win-*.txt`.
- 23 test đỏ lần đầu, đều do test viết cho mac, không có bug trong `apps/win/src`:
  - `compare_x5_core`: `canonicalize` ra `\\?\F:\...` git không nhận; cặp lấy ngược tự dựng `Side` lệch đường dẫn core.
  - `cmdhist_x4`: `/w` không tuyệt đối trên Windows, dùng `C:\w`.
  - `files_*`: Disk giả chỉ hiểu `/`, thêm `slashed()` (lưu ý: đổi cả nội dung chuỗi, test nội dung có `\` sau này phải tránh kit này).
  - `s1_share_table`: nhãn máy dùng `os_name()` thay "Local Mac".
- Clippy cảnh báo ở crate phụ thuộc (không đỏ): `core-desk` `mut` thừa, `host-core` `rustls ring::default_provider` deprecated.

## W3. Màn nhóm A (ĐẠT sau khi sửa)

| Màn | Kết quả |
|---|---|
| Disk, Organize | ĐẠT sau sửa: kế hoạch (11 chuyển, 3 bỏ qua), chạy, hoàn tác, rule, thư mục rỗng vào Recycle Bin. Organize từ chối thư mục trong `AppData` (đúng thiết kế) |
| Disk, Agent data | ĐẠT xem + quét (dữ liệu giả `CLAUDE_CONFIG_DIR` tạm). Move từ chối đúng khi Claude đang chạy. Clean / strip ĐẠT ở W9 (dữ liệu giả có nhóm dọn được và ảnh) |
| Terminal `Ctrl+Shift+H` | ĐẠT trên PowerShell. cmd / Git Bash ĐẠT ở W9 theo thiết kế: pane shell Windows luôn là PowerShell, cmd / bash chỉ chạy lồng trong pane đó và `Ctrl+Shift+H` từ chối đúng (đang chạy lệnh) |
| Thanh trạng thái, chip CLI cũ | ĐẠT: Update / Doctor gõ lệnh, không Enter |

Sáng + tối, không cuộn ngang. 6 lỗi đã sửa:
1. Disk báo "Not available" cả bộ: `host_core::disk::start` chỉ shell Tauri cũ gọi. Win gọi sau boot (`vm/core_source.rs`).
2. Organize rỗng báo "đã sắp xếp hết" dù có file bị bỏ qua.
3. Agent data hiện "-0 files": `sum()` f64 rỗng ra -0.0 (core `agent_data/service.rs` + `vm/disk_fmt.rs`).
4. Agent data kẹt "Measuring" sau scan.
5. Banner lỗi bị cắt chữ.
6. Banner "index rỗng" còn sau khi quét xong.

Test win 2576 pass, 0 fail; clippy sạch.

## W2b. Bỏ thay đổi đã stage của file đổi tên (ĐẠT)

- `vm/git_write.rs` `discard_staged_change`: tên cũ đang có trên đĩa thì chỉ `restore --staged`, không ghi đè file người dùng tạo lại. Test `changes_git8_write::h4_*` (đỏ trước sửa).

## W4a. So sánh + Run (ĐẠT sau khi sửa)

| Màn | Kết quả |
|---|---|
| So sánh, 2 đoạn chữ | ĐẠT (sáng); tối ĐẠT ở W9 |
| So sánh, 2 worktree | ĐẠT (tối), lấy file đúng chiều; sáng ĐẠT ở W9 |
| Run, sửa config | ĐẠT sáng + tối |
| Run, so 2 APK | ĐẠT (tối) |
| Run, release build | ĐẠT mở sheet; build thật CHƯA KIỂM (cần project có keystore, preflight xanh) |
| Run, kiểm bản build | CHƯA KIỂM: không có bản build project thật |

4 nghi vấn của máy mac đều là lỗi thật, đã sửa (test `run_w4.rs`):
1. Lưu config ghi đè file đổi ngoài app: giờ đọc lại, khác thì từ chối, giữ chỗ sửa. Khe nhỏ còn lại: core chưa kiểm phiên bản lúc ghi.
2. Dòng tiến độ build luôn trống: core gửi object `{text}`, win đọc chuỗi.
3. Build lỗi trước khi có `sessionId` kẹt "đang chạy": giữ event (max 64) rồi phát lại; reply không `sessionId` là lỗi.
4. Config dùng chung lưu env dạng chữ thường: thêm dòng cảnh báo.

LOW chưa sửa: hàng sheet kit cao cố định, detail dài nằm sát nhau. `changes_git8_write::m1_*` đỏ 1 lần khi chạy cả bộ lúc máy tải, chạy riêng xanh (theo dõi).

## W4b. History + Settings + Devices

| Màn | Kết quả |
|---|---|
| History: tìm prompt, timeline, tool chưa dùng, recap, export CSV | ĐẠT (tối); sáng ĐẠT ở W9 |
| Settings: công tắc thông báo | LỖI (đã sửa, bug 1); tối |
| Settings: nhắc nghỉ, click menu, secret guard | ĐẠT (tối): core nhận cờ, file prefs của core ghi 0 sau khi thoát; nhắc nghỉ chỉ kiểm bằng cờ + code (chu kỳ 45 phút) |
| Settings: tiếng (ccm.sound) | LOW chưa sửa: không có chỗ nào đọc cờ này |
| Devices: danh sách, App data (đọc), đổi tên + trả lại | ĐẠT (tối) |
| Devices: mở DB trong App data | LỖI (đã sửa, bug 2 ở core) |
| Devices: Wi-Fi connect, đường lỗi | LỖI (đã sửa, bug 3); đường thành công LỖI ở W9 (đã sửa, xem W9 bug 1), ĐẠT sau sửa |
| Devices: chú thích hàng AVD | LỖI nhỏ (đã sửa, bug 4) |
| Sáng cho 3 màn | ĐẠT ở W9 (History, Settings 11 trang, Devices) |

1. Công tắc thông báo theo loại (Waiting/Done/Context) không có chỗ đọc ở win: `vm/notify.rs` `NotifyKind::allowed`, `app/notify_hub.rs` `observe`, `app/root_agent.rs` `check_context`. Test `settings_w4b::*`.
2. `adb exec-out` nhận nhiều tham số nên adb nối lại làm mất dấu nháy: mở DB báo "no app with this package". Sửa ở core, thêm hàm, không đổi kênh: `core-desk/devices/adb_io.rs` `exec_out_words` + `files.rs`. Test `adb_io::tests::exec_out_*`.
3. `features/devices/view.rs` `run` hiện mã lỗi thô (`connect-failed`): dùng `failure_text` (`vm/devices_conn.rs`). Test `devices_w4b::a_failed_connect_*`.
4. Chú thích AVD lặp "API 24 API 24": `vm/devices_caption.rs`. Test `devices_w4b::an_emulator_caption_*`.

Thêm mark e2e cho công tắc, checkbox, nút, rail, ô nhập, thẻ theme.

## W4d. Lệch màu sidebar / tab strip / terminal (ĐẠT)

- Chủ nhân chụp Neutral Dark: rail + sidebar `chrome` 2a2a2a, canvas 0a0a0a, terminal `term.bg` 282c34. Theme sáng còn lệch nặng hơn (terminal tối trên nền sáng).
- `ui/theme_seam.rs` `Theme::seamless()`: tab strip, breadcrumb, terminal well = canvas; sidebar, rail, titlebar lệch max `SIDE_STEP` 0.05 độ sáng. Theme sáng dùng bảng màu terminal tối thì chuyển sang bảng sáng (đổi hành vi). Galaxy vẫn đen tuyền.
- 4 test mới duyệt 30 theme. Light của History, Settings, Devices ĐẠT; sửa thêm mã thô "emulator-missing".
- Theo dõi: `changes_git8_secret::h7_names_with_spaces_and_accents_*` đỏ 2/3 lần chạy cả bộ lúc máy tải, chạy riêng xanh. Cùng kiểu `changes_git8_write::m1_*`. Chưa rõ nguyên nhân.

## W4c. 8 nghi vấn worktree, extension, core (ĐẠT)

- Lỗi thật, đã sửa + test đỏ trước: (1) tạo worktree từ worktree phụ bị lồng đường dẫn; (2) xoá worktree không chạy cleanup của project, giờ `wt-cleanup check/run` trước, lỗi hay huỷ thì không xoá; (3) session đã kết thúc vẫn chặn xoá worktree; (4) huỷ confirm plugin vẫn báo lỗi (core trả `code`); (5) hook gọi không kèm `dir`; (7) `perm-allow` không che secret trong diff.
- (6) một phần: chỉ tên `claude.ai …` nhiều ký tự đặc biệt liền nhau bị lệch; chuẩn hoá theo Claude Code (gộp `_`, cắt đầu cuối).
- (8) guard: `notes-write` nhận `expectedMtime`, lệch thì `conflict`; note chưa tồn tại vẫn chưa được bảo vệ ở lần ghi đầu.
- Còn thiếu: `ext-status`, `ext-mcp` vẫn gọi `dir` null, mục project-level của 2 màn này chưa có.
- Test: win 2604 pass, core 4666 pass, 0 fail; clippy sạch.

## W5. Checkpoint so với cây làm việc (ĐẠT)

- `c7e6e301`: `cp-file-diff` nhận `to:"worktree"`, reply thêm `hash`; `cp-revert-hunk` nhận `expectHash`, lệch thì `changed`; câu tắt checkpoint nói đúng là xoá; thứ tự checkpoint cùng giây ổn định. Win: Turn review có Hunks cho file `M`.
- Review opus: không high; 2 medium + 4 low, đã sửa ở W5b: revert áp hunk trong bộ nhớ (`hunk_apply.rs`), hash lại sát lúc thay, ghi file tạm + rename atomic, giữ line ending, hash dạng stream theo `fs::metadata`, ref `refs/cp/<13 số>` chỉ tạo mới + thử seq kế.
- Test: core 4687 pass, win `turn_wt_w5` 10 pass. `ui-api` `contract_preview` `fwp-get` đỏ 1 lần rồi xanh (theo dõi). Chưa rõ test symlink chạy nhánh thật hay nhánh skip trên máy này.
- Nút Hunks chỉ bật cho file `M`; revert hunk của file mới chưa hỗ trợ.

## W6. Hoàn tác lấy file từ worktree khác (ĐẠT, đã review opus + W6b)

- Review opus: không high; 2 medium (path `a//b`, `./a` lọt qua kiểm cờ; undo kẹt khi `index.lock` bị giữ) + 9 low, đã sửa ở W6b: token ngẫu nhiên 128 bit, kiểm lại hash + index ngay trước checkout, undo chạy ngoài mutex, reply thêm `undoDeletes`. Test win 2624 pass, core 0 fail.

- `bd4c534e`: `wt-take` reply thêm token `undo`; kênh mới `ccm:wt-take-undo` (bản ghi trong RAM, mất khi thoát app, max 32 bản / 64 MB, file max 16 MB, mỗi path giữ lần lấy cuối, token dùng 1 lần). Hoàn tác trả lại byte, sự tồn tại, index entry; từ chối `changed` / `stale` / `expired`, không ghi. File `skip-worktree` / `assume-unchanged` bị từ chối trước và sau hộp hỏi.
- Thêm ngoài đề (đổi hành vi): file chỉ có ở đích giờ lấy được dưới dạng xoá (`delete: true`, `git rm`, hộp hỏi `takedelete`), nút "Xoá ở {branch}". Bỏ cờ phía win là về như cũ.
- Test: win 2621 pass, clippy sạch; core cả bộ 0 fail sau khi chạy lại (`contract_host::disk_channels_match_the_host` đỏ 1 lần rồi xanh, theo dõi).
- Sửa kèm: `scripts/lint-test-ids.mjs` dùng `\` trên Windows làm test `collect on fixture tree` đỏ.

## W7. Bộ cài Preview (ĐẠT sau khi sửa)

- Build: `apps/win/release/Orrery_Preview_Setup_5.0.0-preview.1.exe` 37,5 MB. Cần `ANDROID_HOME` (`%LOCALAPPDATA%\Android\Sdk`) cho bước ký APK, và `cargo install cargo-packager --version 0.11.8 --locked` (máy chưa có). Gói update chưa ký (thiếu khoá preview), `latest.json` không ghi. Bước version ghi đè 3 file version, đã trả lại.
- Sao lưu `%LOCALAPPDATA%\ccm` vào `K:\backup\ccm-2026-12-22`: 57.844 file, 9 GB, 0 file lỗi, 1 thư mục không đọc được.
- Cài `/S`: exit 0. "Orrery Preview" 5.0.0-preview.1 ở `%LOCALAPPDATA%\Orrery Preview`, 4.1.1 còn nguyên ở `%LOCALAPPDATA%\Orrery`.
- Chủ nhân cho thoát 4.1.1 (23/12). Mở Preview: 1 process "Orrery Preview.exe" (core chạy trong process), nghe 127.0.0.1:4317 + 4320 LAN, RAM ~150 MB.
- Mục 2 lần mở đầu: có cửa sổ; có native-first.json, backups\native-first-<ts>, prefs-import-<ts>.json, prefs.json có "imported" (83 key). LỖI: prefs nhập rồi nhưng không áp: ccm.locale=vi mà UI + menu tray tiếng Anh; ccm.tourDone=1 mà vẫn hiện tour "Welcome to Orrery, Step 1 of 4"; ccm.theme=islands-dark (themeFollow=1, nextTheme=random) mà status bar "Neutral Dark". Giao W7a sửa.
- Mục 3 tray: X đóng cửa sổ, process còn, cửa sổ ẩn; bấm trái icon tray hiện cửa sổ; menu tray có Open dashboard, Compact window, Start with Windows (đang tích), Open log folder, Quit; Quit thoát hết sau 0,3 s; mở lại ngay có cửa sổ; chạy exe lần 2 vẫn 1 process.
- Mục 5: 10 file chính (history, notes, aliases, favorites, layouts, run-settings, telegram, github-accounts, notify, adb-devices) trùng hash với backup. Session Claude Code đang chạy hiện live trong sidebar. Hook vẫn gọi bridge của 4.1.1 ở ccm\bin (Preview không ghi đè, bridge Preview khác hash).
- Không lỗi trong shell.log từ lúc mở Preview.
- Phụ: toast AUMID dev.ccm.orrery.shell.dev (data demo, "Permission request") còn trong Action Center từ các lần chạy bản debug trước, che vùng tray; đã xoá history của AUMID dev. Không phải Preview.
- W7a (opus) sửa lỗi prefs: bản native giữ locale / theme / tour ở %APPDATA%\orrery-win\prefs-v1.json, không đọc ccm\prefs.json đã nhập; UI chọn theme / locale trước khi core nhập. Sửa: host-core prefs_boot_import::seed_values (chỉ đọc), win vm/legacy_seed.rs điền chỗ trống 1 lần (cờ legacy_seeded) ngay trong install_globals. themeFollow=1 lấy variant_for(themeBase, OS sáng/tối), chỉ áp 1 lần (native chưa có theo hệ thống liên tục). Commit 3134c084. Test: win 2630, host-core 1304, qa 7/7.
- W7c: sau W7a hộp "Có gì mới" hiện mục 4.1.1 / 4.1.0 đã xem (changelog chưa có mục 5.0). Sửa phía win: chỉ hiện release mới hơn bản đã xem, không có thì không mở; mở tay vẫn ra danh sách mới nhất. Commit ece1b32e. Win 2631 pass.
- Build lại 2 lần, cài đè /S: tiếng Việt, Islands Dark, không tour, không "Có gì mới". prefs-v1.json: locale=vi, theme=islands-dark, tour_done, legacy_seeded.
- Telex: UniKey bật, gõ "tieengs vieetj" vào pane pwsh ra "tiếng việt". ĐẠT.
- 6 pane pwsh mở bằng Ctrl+Shift+T, ĐẠT.
- CHƯA KIỂM (cần chủ nhân): toast + trả lời từ toast, đăng xuất / đăng nhập Windows (autostart), điện thoại đã ghép.

## W8. Chạy lâu 1 giờ (ĐẠT sau khi sửa)

- Lần 1 (23/12 01:20-02:20): Preview đã sửa W7a/W7c, ẩn xuống tray, 6 pane pwsh, 7 session Claude Code (1 đang chạy, 1 chờ). `docs/perf/native/soak-native-run1-win.*`.
- RAM max 216,5 MB (≤ 350, ĐẠT); RAM tăng -1,42 MB/giờ (≤ 4, ĐẠT); handle -0,11 (ĐẠT); CPU max theo giờ 1,13% (< 1,5, ĐẠT); CPU trung bình khi ẩn 1,1% một nhân (< 1, KHÔNG ĐẠT). CPU đều quanh 1%, không có đỉnh: việc định kỳ chạy liên tục khi ẩn. Giao W8a (opus) tìm và chặn khi ẩn.
- Phụ (commit 591e5311): `HostCore::migrate_bridges` không còn ai gọi từ khi bỏ shell Tauri, nên bản native không chép bridge mới vào `ccm\bin` và không chuyển lệnh hook cũ. Win gọi sau boot, chỉ bản release thật (Identity::Real), không chạy trong test / e2e.
- W8a (commit 45b86faa): `registry_has_new` bỏ record của pid đã chết. Đo riêng core: CPU 0,65% xuống 0,10%, chụp bảng process 15 xuống 1 lần / 60 s.
- Lần 2 (23/12, Preview build lại có W8a + bridge, 6 pane pwsh, ẩn tray): RAM max 167,1 MB, RAM tăng -1,47 MB/giờ, handle -0,1, CPU trung bình khi ẩn 0,62%, CPU max theo giờ 0,69%. Tất cả ĐẠT. `docs/perf/native/soak-native-win.*`.
- Sau khi cài lại, `ccm\bin\orrery-bridge.exe` được thay bằng bản của Preview (trùng hash): `migrate_bridges` chạy đúng trên máy thật.
- Phần CPU còn lại (~0,5%): thread vsync GPUI 60 Hz (không sửa được nếu không vá gpui), services-tick, tick VmModel. Dưới ngưỡng, để nguyên.

## W9. Các mục CHƯA KIỂM không cần chủ nhân (ĐẠT sau khi sửa)

Bản e2e build lại (`cargo build --features e2e -j 4`), danh tính debug riêng (dữ liệu, prefs, cache, keyring `Orrery W9` đều trong thư mục TEMP, cổng ngẫu nhiên), không đụng Orrery Preview đang chạy. Ảnh: `.jin/qa/w9-*.png`.

| Màn | Kết quả |
|---|---|
| History, sáng | ĐẠT: số liệu, heatmap, bảng tool, danh sách 24 phiên, tên dài bị cắt `...`, không cuộn ngang |
| Settings, sáng | ĐẠT cả 11 trang: không node nào ra ngoài cửa sổ, chữ không bị cắt |
| Devices, sáng | ĐẠT: hàng điện thoại + 5 AVD, nút đủ tương phản |
| So sánh 2 đoạn chữ, tối | ĐẠT: Inline + Hai cột, dòng dài tự xuống dòng, không cuộn ngang |
| So sánh 2 worktree, sáng | ĐẠT: chọn nguồn / đích, file M / A / D, diff có màu, nút Overwrite / Delete |
| Terminal `Ctrl+Shift+H` cmd / Git Bash | ĐẠT theo thiết kế: pane shell Windows luôn là powershell.exe (`host-core/src/agent_env/presets.rs`), không tạo được pane cmd / bash riêng. Chạy `cmd` và `bash --login -i` lồng trong pane: Enter báo "A command or full screen program is running in this pane", hộp không kẹt, lệnh trong cmd không ghi vào lịch sử (cmd không có shell integration). Lọc / chèn / chạy / xoá 2 bước đã ĐẠT ở W3 trên PowerShell |
| Devices, Wi-Fi connect đường thành công (A33 thật) | LỖI (bug 1), ĐẠT sau sửa: `tcpip 5555`, nối bằng nút Connect, hàng `wifi 192.168.0.154:5555` hiện và tự biến mất / quay lại khi `adb disconnect` / `connect` ngoài app, nút ngắt trong app chạy. Xong đã `adb usb` + `adb disconnect`, máy về chế độ USB (`service.adb.tcp.port` = 0). Không cài / gỡ / xoá gì trên máy |
| Disk, Agent data: Clean | ĐẠT: `CLAUDE_CONFIG_DIR` giả trong TEMP, chọn 3 nhóm (debug logs, shell snapshots, app caches), hộp xác nhận native, xoá đúng 7 file (29,3 KB), file `settings.json` và transcripts còn nguyên |
| Disk, Agent data: Strip images | ĐẠT: 2 transcript 39,5 KB xuống 536 B, bản gốc nằm trong thư mục sao lưu đã chọn (`orrery-transcripts-<ngày>`), banner "Removed images from 2 transcripts (78.1 KB)" |

Bug đã sửa:
1. **Windows: danh sách thiết bị không cập nhật sau lần đầu.** `adb track-devices -l` ghi stdout kiểu text, mỗi `\n` thành `\r\n`, nhưng độ dài frame (4 số hex) đếm `\n`. Frame đầu đúng, từ frame thứ 2 `read_adb_frames` gặp độ dài sai rồi kẹt vĩnh viễn: kết nối Wi-Fi, cắm / rút USB không hiện cho tới khi mở lại app. Sửa `apps/core/crates/core-desk/src/run/parse.rs` (`drop_cr_before_lf`, giữ `\r` cuối chunk) + `run/android/adb_watch.rs` `track_once`. Test `run::parse::tests::adb_track_frames_survive_crlf_translation` (core-desk). Ảnh hưởng cả Run (cùng `AdbWatch`).
2. **Nhãn tab shell sai.** `features/workspace/pane.rs::shell_name` đọc `SHELL` rồi tách theo `/`: khi `SHELL` là đường dẫn Windows (Claude Code, Git Bash đặt) tab hiện cả `C:\Program Files\Git\bin\b...` dù pane chạy PowerShell; mặc định hiện `pwsh` thay vì `powershell`. Sửa: `vm/launch.rs::shell_label` (Windows luôn `powershell`). Test `tests/shell_w9.rs` (đăng ký trong `tests/suite/main.rs`).

Thêm: mark e2e `kit.row.x5-file.<n>` cho hàng file so sánh worktree (`features/compare/worktrees_render.rs`).

LOW chưa sửa:
- Agent data: dialog cuộn trong thân; sau khi bấm Strip / Clean ở cuối trang, banner kết quả nằm trên cùng, ngoài tầm nhìn (phải cuộn lên). Nên cuộn về đầu khi có kết quả.
- Devices: biểu tượng "Online" của hàng điện thoại là vòng xoay màu cam (giống trạng thái đang làm việc), dễ hiểu nhầm là đang kết nối.
- `Ctrl+K` không mở palette khi focus đang ở pane terminal (gõ `^K` vào shell); chỉ ở workspace / tool tab. Đúng thiết kế (`Ctrl+Shift+K` cho terminal, chưa thử) nhưng cần biết khi viết kịch bản e2e.

Kiểm: `cargo test --locked -j 4` ở `apps/win` 2633 pass, 0 fail, 2 ignored; core-desk `adb_track_frames` 1 pass; clippy win sạch; clippy core-desk `-D warnings` đỏ 2 chỗ có từ trước, không phải của W9 (`devices/bundle_stage.rs:38` `mut` thừa, `preview/hunk_apply.rs:33` `sliced_string_as_bytes`); `npm run qa` 8/9, chỉ đỏ `layer-rules::ffi_swift_uses_only_facade` (của máy mac).

## W10. Dọn 6 mục LOW còn lại (ĐẠT, chưa lái bằng e2e)

Kiểm bằng đọc code + test + clippy; chưa chụp ảnh e2e (layout thuần, bản e2e không dựng lại).

1. Agent data: `features/disk/agentdata.rs` `show_note` đặt note rồi cuộn thân dialog về đầu (`scroll: ScrollHandle`, `track_scroll` ở `agentdata_render.rs`). Dùng cho kết quả Strip / Clean, lỗi dừng, lỗi quét bận.
2. Devices: hàng điện thoại Online dùng `Status::Done` (icon check, màu `done`) qua `vm/devices_caption::connection_status`; Offline vẫn `Idle`. Spinner chỉ còn ở banner đang chạy. Test `devices_w4b::an_online_row_is_static_done_*`.
3. `Ctrl+K`: giữ cho terminal (chuỗi `^K` xoá tới cuối dòng), đúng spec golden `sk_palette_chord` và changelog ("Ctrl+Shift+K palette inside terminals"). Phím tài liệu hoá `paletteTerm` = `Ctrl+Shift+K` có sẵn trong bảng phím Settings và keymap win; thêm test `ui::keymap::palette_is_ctrl_k_outside_the_terminal_and_ctrl_shift_k_inside_it`. Chưa bấm thử trong app.
4. `ccm.sound`: win không có playback âm thanh nào, nên bỏ hàng công tắc ở Settings > Notify (nhóm còn lại đổi tên "Quiet hours" / "Giờ yên lặng", key `settingsW10.quietGroup` ở `i18n/x6`). Def `sound` giữ trong `pref_defs` để đồng bộ với core / mac; test `every_def_is_rendered_by_a_page` loại `sound`.
5. Clippy core-desk sạch: `devices/bundle_stage.rs` (`mut builder` chỉ cần trên unix, tách theo `cfg`), `preview/hunk_apply.rs` (`line.as_bytes()[n..]`). `host-core` `rustls::crypto::ring::default_provider` deprecated từ rustls 0.23.48 ("no post-quantum"): không có hàm thay thế trong backend `ring`, chỉ có đường `aws-lc-rs` (đổi dependency), nên để nguyên.
6. Sheet kit: hàng `wrap` có detail dùng `h_auto` + `min_h` + `whitespace_normal` (`ui/kit/sheet_render.rs`), detail dài xuống dòng, không còn bị cắt / dính hàng kế.

Kiểm: `apps/win` 1441 lib + 1108 suite + các bin khác pass, 0 fail; core-desk 833 lib + test khác pass; clippy win `-D warnings` sạch (chỉ còn cảnh báo deprecated của host-core, không phải code win); `npm run qa` 8/9, chỉ đỏ `layer-rules::ffi_swift_uses_only_facade` (máy mac).

Kiểm trên bản cài (23/12, Preview build lại có W9 + W10, cài `/S`): tab pane hiện `powershell`; Devices hàng A33 USB "✓ Đang nối" xanh, đứng yên; `adb tcpip` + `adb connect` ngoài app thì hàng `wifi 192.168.0.154:5555` tự hiện không cần Tải lại, ngắt thì hàng chuyển "Không nối" (thiết bị Wi-Fi đã nhớ, có nối lại / xoá). A33 đã trả về USB. Ảnh `.jin/qa/w10-devices*.png`.

## W11. Updater SHA-256 (ĐẠT, chưa build bộ cài)

Theo quyết định 23/12 (`native-ui/DECISIONS.md`): updater native chạy được khi không có khoá ký.

1. Host (`host-core/src/update.rs`, `update/verify.rs`): `native_prepare_check(.., key)` với `key = pubkey_for(channel).ok()`; `verify_package` có khoá thì cần chữ ký + sha256 (feed thiếu chữ ký vẫn từ chối `signature`), không khoá thì chỉ sha256 (`stage_sha_only`). Thiếu / sai sha256 luôn từ chối. Tên file, kênh, version mới hơn, host tải, max 512 MiB, staging, rollback giữ nguyên.
2. Sha kỳ vọng chỉ đến từ feed (`latest.json`) / `digest` của GitHub asset qua `update.prepare.sha256`, không tính từ file đã tải.
3. `update.env` thêm `signed`; core-desk `Cfg.signed` (thiếu = `true`) chỉ báo `signature` lúc check khi có khoá. `native.rs` nhận `sha256:` prefix (`digest_hex`). Feed host (`feed.rs`): `signature` thành `Option`, `sha256` qua `normalize_sha`, `Query.signed`.
4. `dist-native.mjs`: mảnh feed luôn có `sha256`, chỉ có `signature` khi đã ký (`platformEntry`); `latest.json` ghi cả khi chưa ký; khoá công khai chỉ compile vào khi có cả private key (`buildKeyEnv`), tránh app có khoá mà gói không ký. `release-assets-check.mjs` merge / verify-feed: `signature` tuỳ chọn, rỗng là lỗi. `desktop.yml` không cần đổi: thiếu secret chỉ cảnh báo.

Kiểm: host-core 1289 lib + test khác pass (thêm 9 test `update::sha_only_tests`); core-desk 836 lib pass (thêm 3 test); clippy host-core + core-desk `--all-targets` sạch; `node --test` dist-native + release-assets-check 41/42, đỏ `hooks: autostart …` có sẵn (hooks.nsh checkout CRLF do `core.autocrlf=true`, file không đổi); `npm run qa` chỉ đỏ `layer-rules::ffi_swift_uses_only_facade` (máy mac).

## G2. Cài đè stable lên 4.1.1

Uninstaller Tauri 4.1.1 CÓ chạy và thành công (`/S /UPDATE _?=`): xoá đủ 2972 file `web\` ngày 14/12 (resource của 4.1.1) + `index.html`. Còn lại 1085 file `web\assets\*` ngày 11/11 - 8/12 là chunk hash của các bản Tauri cũ: mỗi lần update Tauri chỉ ghi đè, uninstaller chỉ xoá resource có trong danh sách của bản đang cài, nên chunk cũ không ai xoá. Ngoài `web\` không có file Tauri-only (apk, layout-daemon, 3 exe native đều ship). Sửa `hooks.nsh`: `OrreryRemoveTauriLeftovers` sau khi uninstall Tauri trả 0, chỉ khi `$INSTDIR` == `$OrreryLegacyDir` và `web` là thư mục thật (không junction) thì `RMDir /r "$INSTDIR\web"`. Thêm 2 test harness + test tĩnh, `node --test` 32/33 (đỏ `hooks: autostart …` có sẵn). Máy chủ nhân đã lên 5.0.0 nên bộ cài mới không xoá nữa: xoá tay `%LOCALAPPDATA%\Orrery\web` an toàn (native chỉ dùng `web\index.html`, đã mất).

## G2b. Exe console + version

Lỗi: `Orrery.exe` / `Orrery Preview.exe` release build là PE subsystem 3 (CONSOLE), mở từ Start Menu / autostart hiện thêm cửa sổ Windows Terminal (`conhost.exe` con của Orrery); Tauri 4.1.1 là subsystem 2 (GUI). VERSIONINFO ghi 0.1.0 (version crate).

- `apps/win/src/main.rs`: `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`, debug vẫn console. Không có cờ CLI nào in ra stdout; `eprintln!` không panic khi thiếu handle (std bỏ qua); e2e native mở exe với `stdio: 'ignore'`; core chạy in-process, không có sidecar console.
- Soát spawn: mọi `Command::new` chạy được trên Windows trong `apps/win/src` + `apps/core/crates/*/src` đã có `CREATE_NO_WINDOW` (hoặc `DETACHED_PROCESS`) từ thời Tauri, không phải sửa code spawn. Cố ý hiện: `core-monitor/src/native/launch.rs` (mở terminal ngoài, `CREATE_NEW_CONSOLE`); `native/open.rs` (explorer / editor) và `apps_reg/uninstall.rs` (uninstaller) dùng `DETACHED_PROCESS`, cửa sổ GUI của chúng vẫn hiện bình thường. ConPTY (`core-pty`) không liên quan.
- VERSIONINFO: `apps/win/build.rs` lấy `version` (chuỗi) + `winFile` (4 số) từ `apps/core/version.json` mà `dist-native` ghi trước bước build, qua `apps/win/build_version.rs`; thiếu / hỏng thì về `CARGO_PKG_VERSION`. Manifest `assemblyIdentity` cũng theo `winFile`.
- Test mới `apps/win/tests/console_spawn.rs` (5 test, đăng ký trong `tests/suite/main.rs`): quét spawn thiếu `CREATE_NO_WINDOW` (allowlist có lý do, chặn entry cũ), helper `hide` / `hidden` phải đặt cờ, `main.rs` giữ `windows_subsystem`, parse version.

Kiểm: `cargo test --locked -j 4` trong `apps/win` pass hết (lib 1441, suite 1113, các test khác pass); clippy `apps/win --all-targets` sạch (còn 1 cảnh báo deprecated có sẵn ở host-core); `npm run qa` 6/6 pass. Chưa build bộ cài; cần build lại bản release để kiểm subsystem 2 trên máy thật.

## Open in Orrery (23/12, ngoại lệ 18)

- Core: module mới `host-core/src/adopt/` (plan.rs thuần, flow.rs máy trạng thái có trait `World` để test bằng fake, real.rs đọc snapshot + registry + bảng process, external.rs tập session ngoài). Kênh add-only `ccm:session-adopt` (registry 451 kênh), event `ccm:session-adopt-event`; contract ở `docs/claude-code-integration.md` §11ay. `core-procs/src/stop.rs`: `stop_one(pid, start_ms)` chỉ đóng đúng pid khi start time khớp (±1 s), không bao giờ đóng chính Orrery; `alive(pid, start)`.
- Luật: rảnh thì kiểm lại (tên process, start time, không phải cha của Orrery, không nằm trong pane, registry `sessionId` + `status` idle) rồi dừng, chờ thoát max 10 s, mở pane `--resume`. Đang chạy turn / đang hỏi thì chờ (max 30 phút), không dừng; tự thoát trong lúc chờ thì mở ngay; đổi pid / session / turn mới thì huỷ có lý do. Huỷ được tới lúc gửi lệnh dừng.
- Telegram: nút `oa` trên tin báo của session ngoài, hỏi Có / Không (`oy` / `on`), host method mới `telegram.adopt` (DIRECT 34).
- Phone: lệnh viewer `session.adopt` (role `chat`, `full`; NEEDS 84, SPECS 47). App Android / PWA chưa có nút.
- Win: rail (nhãn "Ngoài Orrery", nút khi hover hoặc khi đang chờ chủ nhân, menu chuột phải), header pane session, Inbox, toast OS (action thứ 2 `orrery://adopt/<machine>/<id>`), hộp xác nhận theo plan (rảnh / bận / đang hỏi / đã thoát), banner chờ có Huỷ, i18n `i18n/x7`.
- Phone Flutter (`apps/mobile`, P1): tag "Ngoài Orrery" + nút "Mở trong Orrery" trên thẻ Monitor và trang chi tiết session (chỉ role chat / full); sheet xác nhận theo plan idle / busy / asking / gone; `start` rồi `confirm` kèm `stamp`; tiến độ bằng `wait` 8 s; Huỷ gửi `cancel`. `flutter analyze` sạch, `flutter test` 1032 pass (14 test mới `test/adopt_test.dart`). Contract thiếu: điện thoại không nhận event `external` / `flow`, nên app gọi `list` khi status terminal đổi.

## Điện thoại Compose (K2)

- "Mở trong Orrery" y hệt bản Flutter: `feature/monitor/domain/AdoptModel.kt` + `AdoptController.kt` (payload `list/start/confirm/cancel/wait`, `wait` 8 s, timeout request 15 s, max 2 lần timeout), `ui/AdoptHost.kt`, `ui/AdoptSheet.kt`; tag "Ngoài Orrery" trên thẻ + hàng Monitor, nút trên thẻ và trang chi tiết (role chat / full), sheet theo plan idle / busy / asking / gone, chờ + Huỷ + Ẩn, kết quả; lúc `start` là shimmer đúng chỗ. `list` gọi lại khi id:status terminal đổi (điện thoại không nhận event).
- Ghép: màn trống Home "Quét mã" + "Không quét được? Dán link ghép"; `PairPaste` nhận `orrery-remote://pair?q=` (định dạng `install_page.rs` `PAIR_SCHEME`) hoặc chuỗi QR thô, có ở bản release (bỏ tab "Nhập mã" chỉ debug); camera bị chặn: "Mở cài đặt camera"; hint "Trên máy tính bấm Ghép điện thoại"; LAN không mở được + QR không có relay = `NoRoute` "Máy tính chưa bật dùng ngoài mạng nhà..."; ghép xong hỏi bật thông báo 1 lần (Android 13+, bỏ qua khi đã cấp).
- Từ ngữ en + vi: LAN / Relay / Noise / Settings > Remote / role full, chat thay theo bảng mục 4 wireframe.
- Chưa làm: nút "gửi yêu cầu bật lên máy tính" khi khác mạng (chưa ghép thì không có kênh tới máy tính).

## Quyết định chủ nhân

- 22/12: đồng ý build bộ cài release ở W7 (`npm run dist:native -- --win --preview`). Chủ nhân tự bấm cài.
- 22/12: chủ nhân dặn để ý ổ cứng không được đầy. Sau mỗi gói đo: `target` một app > 45 GB, F trống < 100 GB hoặc C trống < 30 GB thì `cargo clean --profile dev` app đó giữa 2 gói (không lúc subagent đang build). Mốc lúc dặn: C 107 GB, F 285 GB trống; core target 24 GB, win target 38 GB.
- 22/12 (sau): chủ nhân cho con tự cài bản Preview và tự test W7 (thay cho việc chủ nhân bấm). Vẫn sao lưu `%LOCALAPPDATA%\ccm` trước khi cài; nếu 4.1.1 đang có pane chạy việc thì hỏi trước khi thoát.

## Báo máy mac

- Core đổi (W3): `core-desk/src/agent_data/service.rs` tổng files / bytes dùng `fold(0.0)`, hết "-0 files". Cần build lại core.
- Core đổi (W4b): `core-desk/src/devices/adb_io.rs` `exec_out` gửi lệnh máy thành một chuỗi (`exec_out_words`), sửa mở DB / tải file trong App data. Cần build lại core.
- Core đổi (W4c, chỉ thêm): `ccm:notes-write` nhận `expectedMtime` tuỳ chọn, mã lỗi mới `conflict`; `ccm:perm-allow` che secret phần hiển thị `diff` / `added`; `core_vm::history::tool_stats::mcp_tool_name` gộp `_` cho tên `claude.ai …`. Cần build lại core; mac có thể gửi `expectedMtime` khi lưu note.
- Core đổi (W5, chỉ thêm): `ccm:cp-file-diff` nhận `to:"worktree"`, reply thêm `hash` (chỉ dạng mới); `ccm:cp-revert-hunk` nhận `expectHash`, mã lỗi mới `changed`; `cp-state.list` ổn định trong cùng giây; ref `refs/cp/<seq>` 13 chữ số, chỉ tạo mới. Revert giờ áp hunk trong bộ nhớ + rename atomic (không gọi `git apply`), `detail` của `stale` là chuỗi tĩnh. `CheckpointModel.swift` có thể dùng dạng mới. Cần build lại core.
- Core đổi (W6, chỉ thêm): `ccm:wt-take` nhận `delete` tuỳ chọn, reply thêm `undo`, mã lỗi mới `skip-worktree` / `assume-unchanged`, hộp hỏi kind mới `takedelete` (`host-core/src/text/preview.rs`); kênh mới `ccm:wt-take-undo` (registry 450 kênh, `channels.tsv`). `replace_atomically` chuyển sang `preview/atomic_file.rs`. Cần build lại core; mac có thể thêm nút hoàn tác. Sau W6b: token `undo` là 32 ký tự hex, reply thêm `undoDeletes` tuỳ chọn, path có đoạn rỗng hoặc `.` trả `unknown`.
- Core đổi (W7a, chỉ thêm): `host-core/src/prefs_boot_import.rs` thêm `seed_values` (chỉ đọc `ccm\prefs.json` đã nhập hoặc kho Tauri, trả `Values` / `Nothing` / `Later`). Mac nên kiểm cùng lỗi: prefs nhập từ 4.1 (locale, theme, tourDone) có tới UI SwiftUI không.
- Test đỏ do commit mac `3126c02e2`: `layer-rules::ffi_swift_uses_only_facade` bắt `apps/core/crates/ffi-swift/src/handle.rs:52` (ffi-swift chỉ được dùng `host_core::facade`). Win không sửa ffi-swift, máy mac sửa giúp.
- Core đổi (W8a): `core-monitor/src/monitor/reconcile.rs` `registry_has_new` bỏ qua record của pid đã chết, hết chụp bảng process mỗi 5 s khi `~/.claude/sessions` còn file cũ. Mac được hưởng luôn sau khi build lại core.
- Core đổi (W9, chỉ thêm): `core-desk/src/run/parse.rs::drop_cr_before_lf` + `run/android/adb_watch.rs` bỏ `\r` trước `\n` của `adb track-devices` (chỉ Windows bị CRLF), sửa list thiết bị đứng yên. Mac không đổi hành vi. Cần build lại core cho bản Windows.
- Mac nên kiểm: có gọi `HostCore::migrate_bridges` sau boot không (win thiếu, đã thêm ở `apps/win/src/vm/core_source.rs`).
- App mac nhiều khả năng cũng chưa gọi `host_core::disk::start` sau boot (chỉ shell Tauri cũ gọi), nên Disk báo "Not available". Win sửa ở `apps/win/src/vm/core_source.rs` (start sau boot, stop trước shutdown); mac cần làm tương tự ở phía `ffi-swift` / `apps/mac`.
- Core đổi (W11, chỉ thêm): updater native nhận gói chỉ bằng sha256 khi kênh không có khoá (`host-core/src/update.rs`, `update/verify.rs`, `update/feed.rs`, `core-desk/src/update/{core,mod,native}.rs`); `update.env` thêm `signed`. Mảnh feed mac (`dist-native.mjs`) giờ chỉ có `signature` khi đã ký, `latest.json` ghi cả khi chưa ký; build mac không có private key thì không compile khoá công khai. Cần build lại core; mac chạy `cargo test -p host-core update::` để kiểm `sha_only_tests` trên dmg (tên asset theo arch máy).
- Core đổi (Open in Orrery, chỉ thêm): kênh `ccm:session-adopt` + event `ccm:session-adopt-event` (contract `docs/claude-code-integration.md` §11ay), registry 451 kênh. Mac cần làm phần SwiftUI: nút "Mở trong Orrery" trên hàng session ngoài + header session + Inbox (gọi `{op:"start", terminalId}`, hộp xác nhận theo `plan` idle / busy / asking / gone, rồi `{op:"confirm", terminalId, stamp}`); nghe event `kind:"external"` để gắn nhãn "Ngoài Orrery"; `kind:"flow"` stage `open` thì mở pane resume `sessionId` trong `cwd` (flow từ Telegram / điện thoại cũng dựa vào bước này); banner chờ có Huỷ (`{op:"cancel", flow}`). `confirm` trả `unavailable` khi `ui().has_main()` sai. `core_procs::stop` phần unix dùng `SIGTERM` + bảng process, mac chạy `cargo test -p core-procs stop` để kiểm. Cần build lại core.

## Kết nối tối giản (K1)

2026-12-23, plan `.planning/PLAN-connect-simple.md`, wireframe `.planning/wireframes/connect-simple.html`. Win + core xong mục 0 đến 5.

- Mục 0: adopt `fresh` (session chưa có transcript mở agent mới cùng thư mục, không resume; hộp xác nhận + Telegram báo rõ). Rail: hover / đang gọi thì nút thay tag, giữ tên.
- Mục 1: Settings > Kết nối = 4 thẻ (Điện thoại, Telegram, Thiết bị Android, GitHub), phần Remote cũ gập dưới "Quản lý".
- Mục 2: sheet Ghép điện thoại: tự bật Remote bằng 1 nút trong sheet, role chọn ngay (mặc định Toàn quyền), Dùng ngoài mạng nhà, Copy link ghép, tab Chưa có app (QR tải APK).
- Mục 3: ghép lại cùng máy tự gỡ bản cũ (installId hoặc tên + model, chỉ hello đầu).
- Mục 4: Telegram 3 bước, đọc clipboard khi lấy lại focus, `ccm:telegram-check-token`, tự ghép, tự bật nhận lệnh + gửi tin thử; tuỳ chọn thêm gập lại; nhóm theo project chỉ chọn từ danh sách.
- Mục 5: i18n vi + en `apps/win/i18n/k1/`, bỏ từ Relay / LAN / view-chat-full ở chuỗi cũ.
- Core đổi (K1, chỉ thêm): `ccm:telegram-check-token` (registry 452), `remote-pair-start` nhận `role`, hello nhận `installId`, `devices.json` thêm `install_id`, adopt reply / event thêm `fresh`.
- Báo máy mac: cần làm phía SwiftUI: adopt `fresh` (launch không `--resume` khi `fresh`), trang Kết nối 4 thẻ, sheet ghép (role trong `pair-start`, bật Remote trong sheet, Dùng ngoài mạng nhà, tab Chưa có app), Telegram 3 bước dùng `ccm:telegram-check-token` (clipboard chỉ khi lấy lại focus, che token). Phone (Flutter / Compose) nên gửi `installId` trong `hello` để ghép lại tự gỡ bản cũ chính xác hơn.
