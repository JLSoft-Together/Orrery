# SPEC-10: phát hành, migrate dữ liệu, cắt Tauri

Bản 2 (sau R1), 09/12/2026. Phase: P1 (prefs 4.2.x), P3 (kênh Preview, khoá một bản), P5 (G5 thay bản chính), P12 (cắt Tauri). Nguồn: `PLAN-native-ui.md` mục 3, 6; `DECISIONS.md` (C12 đến C16); `research/R0-digest.md` mục 3, 4; `SPEC-01` (WP-01.10), `SPEC-02` mục C, `SPEC-05`, `SPEC-06`, `SPEC-07` (W10), `SPEC-09`. Chốt cắt ngang theo `reviews/RESOLUTIONS-R1.md` (X1 đến X26) và `reviews/RESOLUTIONS-R2.md` (Y1 đến Y18); câu ghi **[chờ chủ nhân, câu `<id>`]** trỏ id câu hỏi ở trang `https://orrery.jinvu.vn/migrate-engine/r3/`. Dẫn chứng `file:line` theo nhánh `feat/new_engine_ui` ngày viết, đường dẫn tương đối gốc repo. "Chưa kiểm" = chưa đọc code / chưa chạy thử. SPEC-10 là hợp đồng về tên, bundle id, AUMID, asset, khoá một bản, feed; SPEC-05 / SPEC-06 khớp theo.

## 0. Tóm tắt và 10 phát hiện lệch giả định

Kết luận: 3 kênh (Tauri 4.2.x, Preview 5.0.0-preview.N, bản chính 5.0.0) dùng chung data dir `ccm`, keyring service `Orrery`, scheme `agent-monitor://`; chỉ khác tên app, bundle id, thư mục cài, icon, feed. Một khoá single-instance theo data dir (`core-instance`) chặn chạy 2 bản, cộng lớp tương thích để Tauri 4.0 / 4.1 cũng bị chặn. Đường nâng cấp user 4.x lên 5.0 đi qua chính updater hiện có và **bắt buộc dừng ở 4.2** (X11); updater native (cargo-packager-updater trên Windows, updater tự viết port `update_host.rs` trên mac) chỉ nhận lại từ bản 5.0 trở đi. Sau G5 dừng Preview, P6 đến P11 phát thẳng bản chính (C13). Bug vault mất secret khi Keychain lỗi sửa trong 4.2.0, trước mọi thay đổi chữ ký (X12).

| # | Giả định ở yêu cầu / PLAN | Thực tế đã kiểm | Hệ quả |
|---|---|---|---|
| F1 | "Updater Tauri hiện tại" | Không dùng `tauri-plugin-updater`. Updater là tự viết: `core-desk/src/update/*` hỏi GitHub `releases/latest` (`update/github.rs:11`), chọn asset theo tên (`update/pick.rs:12-16`), kiểm `sha256` digest của GitHub, shell chạy installer (`apps/shell/src/update_host.rs:71-73`, `:201-226`) | 4.x lên 5.0 chỉ cần 5.0 có asset đúng tên; mục 5.5 |
| F2 | `ccm.http.env:*` là secret cần sang keyring | Giá trị là **tên môi trường được chọn** (`NO_ENV` hoặc tên env), không phải secret: `apps/web/src/features/files/components/HttpPanel.vue:32-36`, `:66` | Giữ trong `prefs.json`; bỏ việc "sang keyring" (SPEC-02 Q4 bỏ). Secret thật nằm ở keyring (mục 4.3) |
| F3 | Windows đang ký Authenticode | `certificateThumbprint: null` (`apps/shell/tauri.release.json`): bản hiện tại **không ký** | Chủ nhân chốt giữ **không ký** (C17): bỏ Azure Trusted Signing; SmartScreen cảnh báo, có hướng dẫn (mục 5.1); updater vẫn kiểm chữ ký cargo-packager-updater |
| F4 | macOS có Developer ID + notarize | `signingIdentity: "-"`, `hardenedRuntime: false` (`tauri.release.json`): ad-hoc, không notarize; updater còn phải `xattr -dr com.apple.quarantine` (`update_host.rs:62`). `docs/claude-code-integration.md:419`: toast native cần Developer ID | Chủ nhân chốt không đăng ký Apple Developer (C18): giữ ad-hoc, không notarize, không Sparkle, giữ updater tự viết (mục 5.3); Keychain hỏi lại sau mỗi bản mới (mục 4.3) |
| F5 | Version `5.0.0-preview.N` so sánh được | `core-desk/src/update/semver.rs:5-12` cắt hậu tố `-preview.N`: `5.0.0-preview.9` bằng `5.0.0` | Preview không nhận được bản chính, không phân thứ tự preview; WP-10.3 sửa trước P3 |
| F6 | macOS tối thiểu | Tauri `minimumSystemVersion: "11.0"` (`tauri.release.json`), native 15 (C6) | Updater 4.0 / 4.1 trên macOS 11 đến 14 có thể ditto bản 5.0 đè app chạy được rồi không mở nổi; mục 5.6 |
| F7 | Preview chạy song song bản Tauri | Cổng release mặc định cố định 4317 (`core-serve/src/config.rs:6`, `:48-49`), origin localStorage của web là `http://127.0.0.1:4317` | 2 bản đụng cổng và data nên khoá chung là bắt buộc; native phải giữ đúng cổng / origin nếu muốn đọc lại localStorage cũ |
| F8 | macOS Preview "cùng data" | Bundle id khác thì WKWebView store, quyền thông báo, TCC (folder, Local Network), mục Keychain ACL đều **tách theo bundle id** | Prefs phải ở Rust (SPEC-02) mới chia sẻ được; mục 2.3 liệt kê phần không chia sẻ được |
| F9 | Vault an toàn khi đổi chữ ký | `Vault::master(create=true)` coi mọi lỗi đọc Keychain là "chưa có khoá": `self.secrets.get(MASTER)` trả `None` cả khi bị từ chối, nhánh `None if create` sinh khoá mới và ghi đè (`apps/shell/src/vault.rs:172-180`; lỗi bị nuốt ở `:28`) | Mỗi bản ad-hoc mới (cdhash đổi), hoặc mở Preview, có thể làm mọi giá trị `o1:` thành `Broken` vĩnh viễn. Sửa muộn nhất trong 4.2.0 (SPEC-01 WP-01.V, X12) |
| F10 | Regex chọn asset an toàn với Preview | Regex lỏng mac `^Orrery-[A-Za-z0-9_.-]+-<arch>\.dmg$` khớp cả `Orrery-Preview-...-arm64.dmg`; Windows `^Orrery-Setup-...\.exe$` thì không khớp tên Preview (`core-desk/src/update/pick.rs:12-19`) | Asset Preview lọt vào release `latest` thì 4.x mac cài Preview đè `Orrery.app`; `release-assets-check.mjs` chặn trước khi publish (WP-10.10, R1B-12) |

## 1. Bảng kênh và version

Version nguồn: `apps/shell/package.json` (hiện 4.1.0), `ORRERY_VERSION` đọc ở `apps/shell/src/config.rs:7`. Native đọc cùng một nguồn (`scripts/version.mjs` mới sinh `version.json` cho Rust, Swift, NSIS; WP-10.4).

| Kênh | Version | Phase | Nội dung | GitHub release | Cờ `latest` |
|---|---|---|---|---|---|
| Tauri | 4.2.0 | P1 (WP-02.5 + SPEC-01 WP-01.V, WP-10.1, 10.2, 10.3) | Sửa vault (X12), prefs sang `core-prefs`, khoá `core-instance` + giữ plugin single-instance, updater hiểu prerelease + `minOs` + tên asset 5.0; UI không đổi | `v4.2.0` | có |
| Tauri | 4.2.x | P1, P2 | Sửa lỗi, tách Rust; mỗi bản vẫn migrate được lên 5.0 | `v4.2.N` | có |
| Preview | 5.0.0-preview.1 đến N | P3 đến P5 | Native rỗng + fallback web; port dần theo G4, G5 | `preview-v5.0.0-preview.N` | không (`prerelease: true`) |
| Chính | 5.0.0 | sau G5 | Preview qua C15 thì phát hành tên `Orrery`; release đính kèm asset cầu 4.2.N (mục 5.6, X11) | `v5.0.0` | có, sau 45 ngày 4.2.x là `latest` (C15, mục 5.6) |
| Chính | 5.1 đến 5.x | P6 đến P12 | Mỗi nhóm port xong (G6 đến G11) ra 1 bản nhỏ, phát thẳng bản chính, không qua Preview (C13) | `v5.N.0` | có |
| Chính | 5.x cuối P12 | G12 | Gỡ fallback, gỡ Tauri, không còn `apps/web` đầy đủ | `v5.N.0` | có |

Quy tắc:
- Tag Preview tiền tố `preview-v`, luôn `prerelease: true` (`gh release create --prerelease`), để `releases/latest` của mọi bản 4.x không bao giờ thấy Preview. `release.yml` hiện dùng `--latest` (`.github/workflows/release.yml`, dòng cuối); thêm tham số `channel`.
- Số Preview đếm tăng từ 1, không reset khi lên 5.0.0. File version Windows (4 số): Preview `5.N.0.<số preview>`, bản chính `5.N.0.65535`, để bản chính luôn lớn hơn mọi Preview cùng 5.N (công cụ đọc file version như SmartScreen, tuỳ chọn downgrade của cargo-packager không hiểu nhầm là hạ cấp; R1B-30). Test bảng chân trị trong `version.mjs`.
- Mọi bản 5.x mang `prefs.json` v1 (mục 4.5). Đổi schema chỉ sau 90 ngày kể từ 5.0.0 và sau khi 4.2.x không còn là bản mới nhất của ai (mục 4.5).

## 2. Danh tính từng kênh

### 2.1 Bảng cố định

| Mục | Tauri 4.2.x | Preview | Bản chính 5.0 |
|---|---|---|---|
| Tên hiển thị | Orrery | Orrery Preview | Orrery |
| Windows exe / thư mục cài | `Orrery.exe`, `%LOCALAPPDATA%\Orrery` (NSIS `currentUser`, `tauri.release.json`; thư mục cụ thể chưa kiểm) | `Orrery Preview.exe`, `%LOCALAPPDATA%\Orrery Preview` | `Orrery.exe`, `%LOCALAPPDATA%\Orrery` (cùng chỗ để NSIS nâng cấp tại chỗ) |
| macOS bundle | `Orrery.app` | `Orrery Preview.app` | `Orrery.app` |
| Bundle id / identifier | `dev.ccm.monitor` (`tauri.release.json:3`); `dev.ccm.orrery.shell` chỉ ở bản dev (`tauri.conf.json:5`; native debug và QA, Win + mac, dùng lại id này) | `dev.ccm.monitor.preview` (chủ nhân chốt C14, R1A-12) | `dev.ccm.monitor` (giữ, C13) |
| AUMID Windows (toast) | `dev.ccm.monitor` khi cài thật (`apps/shell/src/toast.rs:114-120`) | `dev.ccm.monitor.preview` | `dev.ccm.monitor` |
| Data dir | `%LOCALAPPDATA%\ccm`, `~/Library/Application Support/ccm` (`core-store/src/persist/datadir.rs:13-22`, `core-bridge/src/lib.rs:30-38`) | **cùng** | **cùng** |
| Keyring service | `Orrery` (`apps/shell/src/legacy.rs:29-31`) | `Orrery` | `Orrery` |
| userData cũ | `Agent Monitor` (`legacy.rs:5`, chỉ để đọc bản Electron) | không đọc | không đọc |
| Scheme | `agent-monitor` (`config.rs:8`) | `agent-monitor` | `agent-monitor` |
| Autostart | 1 mục `Orrery` | **cùng tên** mục `Orrery` | **cùng** |
| Asset Windows | `Orrery-Setup-<v>.exe` (`scripts/dist-tauri.mjs:25-27`) | `Orrery_Preview_Setup_<v>.exe` | `Orrery_Setup_<v>.exe` (mẫu `_`, không khớp regex lỏng 4.0 / 4.1, mục 5.6) |
| Asset macOS | `Orrery-<v>-<arch>.dmg` | `Orrery_Preview_<v>_<arch>.dmg` | `Orrery_<v>_<arch>.dmg` (như trên) |
| Feed | GitHub `releases/latest` (`update/github.rs:11`) | `feed-preview` (mục 5.4, cả Win và mac) | `feed-stable` (mục 5.4, cả Win và mac) |
| Icon | hiện tại (`apps/shell/icons/`) | cùng hình, dải chéo "PRE" góc dưới phải, nền tray / dock tím nhạt | hiện tại |
| Webview profile Win | `%LOCALAPPDATA%\ccm\shell-webview` (`config.rs:169`, `window.rs:50`) | **cùng** | cùng |
| Webview store mac | mặc định WKWebView theo bundle id (`window.rs:126-127` chỉ đặt `data_store_identifier` cho E2E; đường dẫn thực chưa kiểm) | store riêng theo `...preview` | như Tauri |

Quy tắc code: một hàm `Channel::current()` trong `host-core` (WP-10.4) trả `{ Tauri, Preview, Stable }` theo `option_env!("ORRERY_CHANNEL")` lúc build; mọi chỗ cần khác biệt đọc từ đó (tên cửa sổ, AUMID, bản feed). **Không** nhánh theo channel ở chỗ tính data dir, keyring, scheme, tên mục autostart: 4 chỗ đó cố tình không phụ thuộc kênh, có test `channel_never_changes_shared_identity` (WP-10.4).

### 2.2 Thiết kế "cùng data dir, khác bundle id"

1. **Cài song song** chỉ cần khác thư mục cài (Windows) và khác tên + bundle id (macOS; 2 bundle cùng id ở 2 đường dẫn bị LaunchServices coi là 1 app, updater cũng nhầm). Nên Preview mới có bundle id riêng.
2. **Dùng chung data** vì mọi trạng thái bền nằm ngoài bundle: file trong `ccm/`, keyring service `Orrery`, `prefs.json` (SPEC-02 C3). Thứ nằm trong bundle id (UserDefaults, WKWebView) chỉ là cache dựng lại được từ `prefs.json` mỗi lần mở (SPEC-02 C5 bước 6).
3. **Không chạy cùng lúc** bằng khoá mục 3: cổng 4317, `prefs.json` một tiến trình ghi, PTY server, `orrery-core` đều giả định 1 chủ.

### 2.3 Phần không chia sẻ được trên macOS (ghi vào release notes Preview)

| Phần | Vì sao | Cách giảm |
|---|---|---|
| Quyền thông báo | Theo bundle id | Preview xin lần đầu. Không có Developer ID (C18): `docs/claude-code-integration.md:419` ghi bản ad-hoc bị từ chối notification; SPEC-06 WP-06.9 đo `UNUserNotificationCenter` với app native ký ad-hoc, không được thì mac chỉ có Dock nảy + badge như hôm nay |
| TCC: Documents / Desktop / Full Disk, Local Network (`apps/shell/Info.plist`, `NSBonjourServices _orrery._tcp`) | Theo bundle id | Màn onboarding Preview nhắc lại 3 quyền; Disk view nói rõ khi thiếu |
| Mục Keychain `Orrery` | ACL gắn app tạo mục; mọi bản ký ad-hoc (C18), designated requirement theo cdhash nên mỗi bản build mới và Preview (khác id) là app khác | Lần đầu mỗi bản mới hỏi "Always Allow" (sau mỗi update, không chỉ lần đầu). Hôm nay từ chối có thể làm `vault.rs` sinh khoá mới đè (F9); sau SPEC-01 WP-01.V (muộn nhất 4.2.0) lỗi đọc chỉ báo "không dùng được" + thử lại, không tạo khoá. Test máy thật mục 4.3 |
| Cookie / đăng nhập của Browser pane | WKWebView store theo bundle id | Chấp nhận trong Preview; bản chính 5.0 giữ `dev.ccm.monitor` nên lấy lại store cũ |
| Login item (LaunchAgent) | Plist trỏ đường dẫn app | Mục 3.5 |

## 3. Khoá chạy một bản

### 3.1 Cơ chế (theo data dir, không theo kênh)

| Thành phần | Windows | macOS |
|---|---|---|
| Khoá | Named mutex `Local\orrery-instance-<hash8>` + `LockFileEx` trên `<data dir>\instance.lock` | `flock(LOCK_EX \| LOCK_NB)` trên `<data dir>/instance.lock` |
| `<hash8>` | 8 hex đầu SHA-256 của đường dẫn data dir đã canonical hoá, chữ thường | không dùng (khoá là file) |
| Kênh điều khiển (ctl) | Named pipe `\\.\pipe\orrery-ctl-<hash8>`, DACL chỉ user hiện tại | Unix socket `<data dir>/ctl.sock`, mode `0600` (max 104 byte đường dẫn, quá thì dùng `$TMPDIR/orrery-<uid>-<hash8>.sock`) |
| Thông tin app | `<data dir>/instance.json`: `{ "pid", "channel", "version", "ctlToken", "startedAt" }`, **chỉ `core-instance` của process app ghi** (Y2), ghi nguyên tử sau khi spawn `orrery-core` và ctl nghe xong (thứ tự dưới bảng), file mode `0600` (Windows: DACL chỉ user). Không chứa mục PTY | như Windows |
| Hết hạn | Mutex tự nhả khi process chết | `flock` tự nhả khi process chết |

Chọn `flock` thay `NSDistributedLock`: `NSDistributedLock` để lại file khoá cũ sau crash và phải tự phá khoá; `flock` do kernel nhả. Khoá keyed theo data dir nên sandbox E2E (data dir tạm) tự có khoá riêng.

Khoá lấy **đầu tiên** lúc khởi động, trước `Prefs::open`, trước spawn `orrery-core` (SPEC-02 C3 cần "một tiến trình ghi"). Crate mới `apps/core/crates/core-instance` (thuần Rust, test được): `acquire(data_dir) -> Outcome { Owner(Guard) | Other(Peer) }`, `Peer::hello/quit/link/show`. Đây là thiết kế duy nhất cho cả 3 kênh và 2 nền tảng (X10); SPEC-05 mục 4.4, SPEC-06 mục 3.2 chỉ gọi crate này. Handle / fd của khoá không kế thừa sang process con, để khoá nhả ngay khi app chết. Crash hay buộc thoát thì PTY đóng cùng app (chốt C10/C22), mở lại khôi phục bằng `--resume`.

Vị trí crate (R2A-07): `core-instance` có trong bảng crate và bảng cạnh chuẩn SPEC-00 mục 1.2, 3.1 (Y7); phụ thuộc `serde_json`, `windows-sys` / `libc`; được dùng bởi `host-core` (façade `instance_acquire` cho mac), `apps/win`, `apps/shell` (4.2). Crate chỉ lo khoá, ctl và lớp tương thích (`core_instance::compat`, bộ lọc đối số chung Win / mac); autostart **không** nằm ở đây mà ở `host-core::autostart` (mục 3.5).

Thứ tự khởi động (khớp SPEC-00 mục 2.4 bước 3): (1) `acquire` lấy khoá; (2) spawn `orrery-core` mới (không có chế độ giữ session, chốt C10/C22: crash hay buộc thoát thì PTY đóng cùng app); (3) rồi mới bật ctl và ghi `instance.json`. Bản thứ hai mở trong khoảng (1) đến (3) thấy khoá đã giữ nhưng chưa có `instance.json` mới, thử `hello` theo dòng "2 bản cùng khởi động" mục 3.2. Preview crash rồi mở bản chính (hoặc ngược lại): terminal cũ đã đóng cùng app trước, bản mở sau khôi phục pane theo `ccm.workspace.restoreMode` + `--resume` (ANSWERS-R3 C23). Test L0 `core-instance`: `instance_json_has_no_pty_field`; dòng ma trận "crash Preview rồi mở 4.2 / 5.0" ở `instance-matrix.mjs`.

Lớp tương thích với Tauri 4.0 / 4.1 (X10; 2 bản này chỉ biết `tauri-plugin-single-instance 2.5.5`, `apps/shell/src/main.rs:183-185`):

| Nền tảng | Plugin dùng | Native (Preview, 5.x) làm thêm |
|---|---|---|
| Windows | mutex `dev.ccm.monitor-sim`, cửa sổ `dev.ccm.monitor-sic` / `-siw`, `WM_COPYDATA` `dwData = 1543` (`tauri-plugin-single-instance-2.5.5/src/platform_impl/windows.rs:93-160`) | **giữ mutex** này + cửa sổ message-only cùng tên, nhận args chuyển vào `Peer::link` / `show`; 4.0 / 4.1 mở sau thì gửi args rồi thoát |
| macOS | Unix socket `/tmp/dev_ccm_monitor_si.sock`, ghi `cwd\0\0args` (`.../macos.rs:63-74`, `:80-97`) | **nghe** socket này, cùng xử lý; tạo socket quyền `0600`, kiểm `getpeereid` cùng uid, chỉ nhận đối số là URL `agent-monitor://` qua `links::parse` hoặc `--hidden`, bỏ mọi thứ khác, qua `LinkRate` 10 / phút (Y11, R2A-22; SPEC-06 mục 3.2). Windows áp cùng bộ lọc đối số cho `WM_COPYDATA` (SPEC-05 mục 4.4) |

4.2.x Tauri giữ plugin song song (WP-10.1 bước 4) và thêm `core-instance`, nên mọi tổ hợp đều thấy nhau. Lớp tương thích gỡ cùng lúc bỏ hỗ trợ nâng cấp trực tiếp từ 4.0 / 4.1 (mục 6.1).

Giao thức (JSON một dòng mỗi message, mỗi request mang `ctlToken` đọc từ `instance.json`, so sánh thời gian hằng):

```json
{"v":1,"op":"hello","token":"..."}
{"v":1,"ok":true,"channel":"preview","version":"5.0.0-preview.3","pid":4120}
{"v":1,"op":"quit","token":"...","reason":"channel-switch","timeoutMs":30000}
{"v":1,"ok":true,"state":"quitting"}
{"v":1,"ok":false,"error":"declined"}
{"v":1,"op":"link","token":"...","url":"agent-monitor://focus?k=a&t=b"}
{"v":1,"op":"show","token":"..."}
```

`quit` đi vào đúng luồng thoát hiện có (`HostCore::confirm_quit`, SPEC-01 WP-01.10; hiện là `lifecycle::quit_prompt` `apps/shell/src/lifecycle.rs:116-153`, hỏi pane còn sống, file chưa lưu, run đang chạy) rồi `shutdown()`. Người dùng bấm Hủy ở bản đang chạy thì trả `declined`. Thoát = PTY và agent trong pane chết như mọi lần thoát app; được báo trong hộp thoại ở mục 3.2.

### 3.2 Hành vi khi bản thứ hai mở

| Tình huống | Hành vi |
|---|---|
| Cùng kênh, cùng version | Như hôm nay (`tauri_plugin_single_instance` gọi `links::second_instance`, `apps/shell/src/main.rs:183-185`, `links.rs:198`): gửi `link` hoặc `show`, thoát 0 |
| Cùng kênh, version khác (vừa update) | `show` rồi thoát; installer đã tự đóng bản cũ (hooks mục 5.1) |
| Khác kênh, mở bằng deep link | Gửi `link` cho bản đang chạy, thoát, **không hỏi** (link chạy ở bản nào cũng được) |
| Khác kênh, mở bằng icon | Hộp thoại hệ thống: "Orrery Preview đang chạy. Thoát nó để mở Orrery? Pane đang chạy sẽ đóng; hàng đợi prompt và lịch resume trong phiên sẽ mất." (dòng thứ hai vì sessionStorage không sống qua đổi kênh, mục 4.6 dòng 18, Y16). Nút **Thoát và mở** / Hủy. Chọn thoát: gửi `quit`, chờ nhả khoá tối đa 30 s (poll 200 ms), rồi khởi động tiếp |
| `quit` trả `declined` hoặc quá 30 s | Hiện "Bản kia chưa thoát", thoát 0, không kill |
| Bản đang chạy là Tauri 4.0 / 4.1 (chưa có `instance.json`) | Phát hiện bằng quét process (Windows `Orrery.exe` dưới `%LOCALAPPDATA%\Orrery`, macOS `NSRunningApplication` bundle id `dev.ccm.monitor`); hiện "Đóng Orrery 4.1 trước", **không** tự kill (nguy cơ mất file chưa lưu) |
| Native (Preview / 5.x) đang chạy, Tauri 4.0 / 4.1 mở sau | 4.0 / 4.1 thấy mutex plugin (Win) / socket plugin (mac) do native giữ, gửi args rồi thoát 0; native xử lý như `link` / `show` (lớp tương thích mục 3.1) |
| Khoá giữ bởi process đã chết | Không xảy ra với mutex / flock; `instance.json` cũ bị ghi đè; `orrery-core` cũ đã đóng cùng app (chốt C10/C22) |
| Buộc thoát có chủ ý (End task, Force Quit, tắt máy khi app mở) | Xử lý như crash (chốt C10/C22): PTY đóng cùng app, mở lại khôi phục bằng `--resume`. Tắt máy: app gọi `pty.stop()` khi nhận thông báo tắt máy (SPEC-05 mục 4.7a, SPEC-06 mục 3.5); End task / Force Quit thì stdin EOF đóng PTY |
| 2 bản cùng khởi động | Mutex / flock chọn 1 chủ; bản thua thử `hello` tối đa 5 lần cách 200 ms (chờ `instance.json` mới), sau đó coi như "chưa thoát" |

### 3.3 Ngoại lệ E2E

`ORRERY_E2E_NO_SINGLE=1` (đã chọn ở SPEC-09 dòng 311) chỉ có hiệu lực khi **cả 3** đúng: build có cargo feature `e2e` (không có trong `default`, SPEC-09 mục bảo mật bridge), `CCM_DATA_DIR` trỏ thư mục tạm, `CCM_KEYRING_SERVICE != Orrery`. Đây là cổng `devtools_gate` hiện có (`apps/shell/src/config.rs:49-64`, test `:216-234`); `core-instance` dùng lại đúng hàm đó, không viết cổng thứ hai. Hiệu lực: bỏ ctl, bỏ ghi `instance.json`, vẫn lấy `flock` trên data dir tạm (không tranh bản thật). E2E `shell-crash-recover` chạy được cả khi bật cờ này (pane khôi phục bằng `--resume`). Bản release (không feature `e2e`) bỏ qua biến này hoàn toàn, có test nhị phân của `check-no-bridge.mjs` (SPEC-09) quét thêm chuỗi `ORRERY_E2E_NO_SINGLE`.

Hôm nay Tauri đã làm tương tự: `if !config::e2e_isolated() { single_instance }` (`main.rs:183`). 4.2.x giữ nguyên điều kiện đó cho `core-instance`.

### 3.4 Deep link `agent-monitor://` khi 2 bản cùng cài

- Windows: `HKCU\Software\Classes\agent-monitor` chỉ có 1 giá trị lệnh; installer nào chạy sau thắng. Quy tắc: installer bản chính luôn ghi; installer Preview chỉ ghi nếu khoá đăng ký chưa có. Thêm (R1A-32): app đang chạy tự kiểm khoá mỗi lần mở, khoá thiếu hoặc trỏ exe không còn tồn tại thì ghi lại về mình (chỉ HKCU, chỉ bản phát hành; SPEC-05 mục 4.5).
- macOS: LaunchServices chọn tuỳ ý giữa 2 app cùng khai `CFBundleURLTypes`. Bản chính tự đặt mình làm handler mặc định mỗi lần chạy (`NSWorkspace.setDefaultApplication(at:toOpenURLsWithScheme:)`, macOS 12+); Preview chỉ đặt khi chưa có handler (SPEC-06 mục 5.6).
- Vì khoá chung nên bản nào được hệ điều hành mở cũng đúng: `acquire` thấy bản kia đang chạy thì `link` qua ctl (mục 3.2 dòng 3); không ai chạy thì bản được mở xử lý. Không cần biết "bản nào nhận". Hiện tại link bị xếp hàng đến khi page sẵn sàng (`LinkGate`, `links.rs:55-64`, `:159-170`); `core-instance` chuyển link thành `Peer::link` và phía nhận đi vào cùng `LinkGate` (SPEC-01 WP-01.10).
- Toast Windows dùng scheme làm nút (`CCM_TOAST_LINK`, `config.rs:153-155`) và macOS dùng `CCM_TOAST_BACKEND` (`config.rs:156-158`); không đổi.

### 3.5 Autostart chỉ 1 bản

- Một mục duy nhất tên `Orrery`: Windows `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Orrery` (hooks hiện ghi đúng `PRODUCTNAME` kèm `--hidden`, `apps/shell/nsis/hooks.nsh` cuối file; tên Run key do plugin autostart đặt là chưa kiểm), macOS LaunchAgent (`MacosLauncher::LaunchAgent`, `main.rs:188`; tên plist chưa kiểm).
- Preview không dùng tên khác. Bật "Khởi động cùng máy" ở kênh nào thì mục trỏ vào exe của kênh đó; Settings hiện "Đang trỏ tới Orrery Preview" (chủ nhân chốt C28).
- Installer của kênh X chỉ ghi lại mục nếu mục đang trỏ vào thư mục cài cũ của chính X (tránh Preview đoạt login của bản chính). Cơ chế `OrreryHadLogin` ở hooks (`hooks.nsh` đầu file) là mẫu.
- Hôm nay trạng thái bật / tắt là của OS (`tray.rs:25` đọc `autolaunch().is_enabled()`); `host-core::autostart` (WP-10.4; không đặt trong `core-instance` để crate khoá chỉ lo một việc, R2A-07) bọc lại cho native: Windows registry (SPEC-05 mục 4.6), macOS **LaunchAgent plist** cùng tên plist của plugin hiện tại (SPEC-06 mục 5.5 đã chọn; `SMAppService.mainApp` gắn theo bundle id nên Preview và bản chính sẽ thành 2 mục, và không truyền được `--hidden`). User đã tắt ở Task Manager (`StartupApproved`) thì installer không bật lại (bảng dữ liệu D13 của R1B).
- Khi G5 thay bản chính: installer 5.0.0 trỏ lại mục `Orrery` nếu nó đang trỏ Preview, rồi gỡ Preview (mục 5.7).

## 4. Migrate dữ liệu

### 4.1 Prefs: ~190 key `ccm.*` (P1, trên Tauri 4.2.0)

Thiết kế đầy đủ ở `SPEC-02` mục C. Phần SPEC-10 sở hữu: **trình tự phát hành, thử, phục hồi**.

| Bước | Nội dung | Kiểm |
|---|---|---|
| 1 | 4.2.0 mở, không có `prefs.json`: mode `import`, shim gửi toàn bộ `ccm.*` qua `ccm:prefs-import` mode `First` (SPEC-02 C5.3) | Unit + E2E "đặt 20 key, xoá localStorage, mở lại, đủ 20 key" (C6 dòng Kiểm) |
| 2 | Trước khi ghi `prefs.json` lần đầu: `backups/prefs-import-<ts>.json` chứa nguyên entries, giữ 3 bản (C6) | Test: file backup có đủ key, bản thứ 4 xoá bản cũ nhất |
| 3 | `prefs.json` ghi nguyên tử `.tmp` + fsync + rename (C3) | Test kill giữa chừng không để file hỏng |
| 4 | localStorage cũ **không xoá** và shim vẫn ghi thông qua (C5.4): quay về 4.1.x vẫn thấy dữ liệu đến lúc nâng cấp | Test: sau import, `localStorage.getItem` còn nguyên |
| 5 | Lần mở sau: mode `serve`, key chỉ ở localStorage đi `Merge` (idempotent, C6) | Chạy 3 lần cho cùng `prefs.json` |
| 6 | Settings > Diagnostics hiện `imported.count`, thời điểm, số key bị từ chối (chỉ tên key, không giá trị) | Test hiển thị |
| 7 | Soak: 4.2.0 phải là bản `latest` ít nhất 2 bản vá hoặc 14 ngày trước khi Preview đầu ra mắt | Cổng thời gian, ghi vào checklist phát hành |
| 8 | Không mất lần ghi mới nhất (X15, R1B-09, Y12): flush **đồng bộ** khi quit và trước khi chạy installer update; trong panic hook flush bằng `try_lock` có deadline 200 ms (thread panic có thể đang giữ khoá prefs; quá hạn thì ghi snapshot cuối, không chờ khoá vô hạn) rồi abort. **`rev` theo từng key** (`revs: {key: n}` trong `prefs.json`, `ccm-shell.prefsRevs` trong localStorage; thiết kế ở SPEC-02 C3): ở mode `serve`, chỉ key có rev phía page lớn hơn rev của chính key đó trong file mới được gửi lại; key khác giữ bản file (merge theo key, không đè cả file) | Test kill -9 ở 50 / 150 / 240 ms sau `setItem`, mở lại giá trị còn (SPEC-02 WP-02.5); `newer_merge_does_not_override_newer_native_key`; `panic_while_prefs_locked_still_exits` (thoát ≤ 300 ms) |
| 9 | Giá trị > 4 MB: không im lặng từ chối; báo lỗi rõ ở Diagnostics (tên key + cỡ) và vẫn nằm trong backup | Test key 5 MB |
| 10 | Đủ mọi key: fixture localStorage thật 190 key (đã ẩn dữ liệu riêng, có key > 1 MB, unicode, 3 tiền tố động); test mã hoá ngược: Rust ghi mọi `PrefKey<T>`, vitest đọc bằng đúng hàm `read` của store | Chạy ở G1, G2 và trước mỗi bản 5.x |

Key bị lọc (secret regex `core-desk/src/backup/format.rs:48`) báo trong Diagnostics, không mất âm thầm. Key `ccm.http.env:<dir>` vào `prefs.json` bình thường (F2, X22).

### 4.2 Layout, workspace, prompt, account

| Thứ | Nơi lưu hôm nay | Cách giữ | Kiểm |
|---|---|---|---|
| `ccm.workspace.panes`, `ccm.layoutGroups`, `ccm.launchTemplates`... | `prefs.json` (chuỗi nguyên văn, SPEC-02 C2) | Native đọc / ghi cùng chuỗi, đúng thứ tự key | WP-02.11 "đọc / ghi layout thật không đổi byte" |
| Layout, cmdhist, prompts, accounts, run, devices, telegram, remote, update, agent data, backup | Đã ở Rust (R0 mục 4), file trong `ccm/` | Không đổi định dạng ở 5.x | Fixture từ `ccm/` thật của chủ nhân: mở bằng 5.0, so từng file (băm) trước / sau khi chỉ mở rồi thoát |
| Pane đang chạy | RAM, PTY server `orrery-core` | Không sống qua đổi kênh (thoát app = đóng PTY); khôi phục theo `ccm.workspace.restoreMode` + `claude --resume` | E2E: đóng Preview, mở bản chính, pane hiện lại với `--resume` |
| Ghép đôi điện thoại, khoá E2E, push token | `ccm/` + keyring (`apps/shell/src/remote/devices.rs`, `push.rs`, vault) | Không đổi; relay + app Orrery Remote không biết kênh | E2E `v97-device.cjs` tương đương trên native |

### 4.3 Secret

- Không cần migrate secret: mọi secret đã được niêm ("sealed") bằng khoá `safe-storage-key` trong keyring service `Orrery` (`vault.rs:13-14`; dùng ở `core-desk/src/keychain.rs`, `core-desk/src/telegram/settings.rs:34-51`, `remote/devices.rs`, `remote/push.rs`). 3 kênh dùng cùng service nên đọc được nhau.
- `electron-safe-storage-key` (`vault.rs:14`) và `legacy.rs` (đọc `Local State` Electron bằng DPAPI / Keychain `Orrery Safe Storage`) là đường nâng cấp từ bản Electron cũ; giữ nguyên cho đến P12, rồi xoá (mục 6).
- **Sửa bug vault trong 4.2.0, trước mọi thay đổi chữ ký** (X12, F9; chủ WP là SPEC-01 WP-01.V, R2B-20; thời điểm: chủ nhân chốt C21, phát hành trong **4.1.x kế tiếp**, code đã sửa ở commit `41545980`; "muộn nhất 4.2.0" chỉ còn là chặn dưới): `Secrets::get` trả `Result<Option<String>>`; chỉ tạo khoá khi lỗi là `NoEntry`; lỗi khác (từ chối, Keychain khoá, lỗi IO) thì không tạo khoá mới, `available() == false`, báo user ở Settings + Diagnostics và cho thử lại. Lưu dấu vân tay khoá (8 byte đầu SHA-256) ở `ccm/vault.id`; khoá đọc được khác dấu vân tay thì không seal gì mới, hiện cảnh báo. Test L0 trong `vault.rs` với `Secrets` giả: trả `Err(Denied)` thì `available() == false` và không có lời gọi `set`; `Err(Denied)` rồi `Ok` thì vẫn giải được giá trị cũ.
- macOS: Keychain ACL, mục 2.3. Mọi bản ký ad-hoc (C18) nên designated requirement theo cdhash, Keychain hỏi lại **sau mỗi update**, không chỉ lần đầu. Test máy thật (WP-10.4, cổng G3, sau SPEC-01 WP-01.V): 4.1 ad-hoc tạo mục, rồi 4.2 đọc, rồi Preview đọc, rồi 5.0 đọc, rồi update 5.0.N lên 5.0.N+1 (cdhash khác) đọc; mỗi bước bấm cả Deny lẫn Always Allow; Deny thì app báo "Chưa đọc được kho bí mật, bấm Thử lại", không tạo khoá mới; `data-snapshot.mjs` kiểm mọi giá trị `o1:` còn giải được. Hướng dẫn trong release notes mỗi bản mac: "Hộp hỏi Keychain sau update là bình thường, nhập mật khẩu đăng nhập, chọn Always Allow". `kSecAttrAccessGroup` chung không dùng được (cần Developer ID + provisioning profile).
- Dev và E2E dùng service riêng `Orrery Dev` / `Orrery E2E` (`legacy.rs:30`, `config.rs:59`): giữ, Preview **không** được dùng chúng.

### 4.4 Dữ liệu WebView còn lại

| Dữ liệu | Win | mac | Xử lý |
|---|---|---|---|
| localStorage của origin `http://127.0.0.1:4317` | LevelDB trong `shell-webview\EBWebView\Default\Local Storage\leveldb` (đường dẫn con chưa kiểm) | SQLite trong store WKWebView theo bundle id (đường dẫn chưa kiểm) | Chỉ đọc khi **không có `prefs.json`** (người dùng tải tay Preview / 5.0 khi đang ở 4.0 / 4.1; đường updater đã bắt buộc qua 4.2, mục 5.6). Windows: tái dùng `webstorage::read_leveldb` + `chromium_entry` (`apps/shell/src/webstorage.rs:43-47`, `:81-109`), dời vào `host-core::prefs_boot`. macOS: spike WP-10.9 đọc SQLite; Preview có bundle id khác nên **không thấy** store của bản Tauri, vậy nếu spike không khả thi thì màn chặn hướng dẫn "Cài Orrery 4.2 (link tải trực tiếp asset 4.2.N), mở 1 lần" (không còn ngõ cụt vì 4.2.N luôn có trên trang release). Giữ bộ đọc LevelDB tới khi bỏ hỗ trợ nâng cấp trực tiếp từ 4.0 / 4.1 (X11, mục 6.1) |
| Cookie, đăng nhập Browser pane, cache | `shell-webview` (cùng profile, native dùng lại đường dẫn) | Mất khi sang Preview, giữ khi sang bản chính | Ghi rõ ở release notes Preview |
| localStorage sau khi native chạy | Fallback web được nạp lại từ `prefs.json` mỗi lần mở (SPEC-02 C5.6), nên localStorage chỉ là bản sao | như Win | Không còn ai tin bản sao |

Điều kiện xoá localStorage cũ (P12 trở đi, không trước): (a) `prefs.json` tồn tại + backup `prefs-import-*` tồn tại; (b) fallback web đã gỡ (SPEC-07 WP-07.14) nên không còn page nào đọc `ccm.*`; (c) cờ `prefs.legacyPurged` chưa đặt. Khi đủ: một lần gọi `ClearBrowsingData` kiểu `LocalStorage` cho origin `127.0.0.1:4317`, không đụng cookie. Không xoá thư mục `shell-webview` (Browser pane cần).

### 4.5 Hạ cấp 5.0 về 4.2 (và 4.1)

| Hướng | Điều kiện đọc được | Bảo đảm |
|---|---|---|
| 5.x về 4.2.x | 5.x ghi `prefs.json` **v1**, tên key + chuỗi giá trị y như Tauri (SPEC-02 mục H dòng 3); key riêng của native chỉ dùng tiền tố `ccm.native.*` (4.2 import thành key lạ, vô hại) | Test `downgrade_roundtrip`: native ghi, 4.2 đọc đủ key cũ |
| 5.x về 4.1.x | localStorage còn nguyên đến lúc nâng cấp (mục 4.1 bước 4) nhưng **không** nhận thay đổi từ 5.x | Ghi rõ: về 4.1 mất cài đặt chỉnh sau khi nâng cấp |
| Schema 2 (đổi tên key, SPEC-02 C7) | Làm sớm nhất 90 ngày sau 5.0.0, và chỉ khi 4.2.x ẩn khỏi mọi feed | Trước khi migrate: `prefs.v1.json.bak-<version>`; 4.2.x cuối có nhánh "version lớn hơn thì chỉ đọc + biểu ngữ" (SPEC-02 C3 dòng "Migration") |
| Data dir khác | `ccm/` file không đổi định dạng ở 5.x; thêm file mới thì 4.2 bỏ qua | Test: mở 5.x rồi 4.2 trên cùng thư mục, `cargo test` các store đọc không lỗi |

### 4.6 Checklist dữ liệu không được mất (R0 mục 3, 4 và PLAN mục 1.4)

| # | Dữ liệu | Có trong | Test chạy ở |
|---|---|---|---|
| 1 | ~190 key `ccm.*` | `prefs.json` | G1, G3 |
| 2 | Layout / workspace panes, nhóm layout, template | `prefs.json` + file layouts | G3, G5 |
| 3 | Prompt, prompt queue, notes, resume text | `prefs.json` (`prompts.coreMigrated`) + `ccm/` | G3 |
| 4 | Account GitHub (PAT sealed), DeepSeek, Telegram token | `ccm/` + keyring `Orrery` | G3 |
| 5 | Ghép điện thoại, khoá E2E, push token | `ccm/` + keyring | G3 |
| 6 | Telegram pairing | `ccm/` | G3 |
| 7 | Backup tự động (`pre-update`, `backups/`) | `ccm/backups/` | mọi bản có đường update |
| 8 | Disk index, journal | `ccm/disk/` | G11 |
| 9 | Timeline, usage cache, aliases | `ccm/` | G3 |
| 10 | Đăng nhập Browser pane | `shell-webview` | Win: giữ; mac: chỉ bản chính |
| 11 | Mục autostart (kể cả `StartupApproved` tắt bởi user) | registry / LaunchAgent | G3, G5 |
| 12 | `ccm/bin/orrery-bridge` mà hook / statusline trong `~/.claude/settings.json` trỏ vào (`core-desk/src/bridge/install.rs:13-20`, `bridge/mod.rs:63`, `apps/shell/src/lifecycle.rs:358-366`) | `ccm/bin/` | G3, G5: đổi kênh qua lại 3 lần, bridge vẫn đúng giao thức với serve của kênh đang chạy; cài lại khi file đang bị hook chạy (Windows khoá file) không làm hook hỏng (R1B-21) |
| 13 | `updates/pending.json` (văn bản chưa lưu ghi lúc update 4.x, `apps/shell/src/update_host.rs:231-241`) | `ccm/updates/` | Update 4.2 lên 5.0 có buffer chưa lưu: mở lại thấy nội dung |
| 14 | `AppUserModelId` + shortcut Start Menu | `HKCU\Software\Classes\AppUserModelId`, Start Menu | Gỡ Preview không xoá đăng ký của bản chính |
| 15 | Quyền TCC / thông báo mac | theo bundle id | Dòng QA onboarding Preview |
| 16 | Profile WebView2 dùng chung (D8 của R1B, Y16): thoát bản chính rồi mở Preview ngay khi process WebView2 cũ còn sống, hoặc "Thoát và mở" đổi kênh | `%LOCALAPPDATA%\ccm\shell-webview` | G3, G5: E2E `e2e/migrate/webview-profile-handoff` thoát kênh A, mở kênh B trong ≤ 2 s, 10 lần liên tiếp; webview tạo được (backoff env của SPEC-07 mục 2.4), localStorage + cookie Browser pane còn; mọi kênh cùng env option (test thuần so option 2 kênh) |
| 17 | Đường dẫn exe tuyệt đối ghi ra file ngoài data dir (D12 của R1B, Y16): Codex `~/.codex/config.toml` (mục MCP `orrery`), DeepSeek `~/.codewhale/*`, `~/.claude/settings.json` / `.claude.json` (MCP, hook, statusline), Run key, LaunchAgent | file của tool ngoài | WP-10.4 bước kiểm kê: `rg` mọi chỗ code ghi đường dẫn exe / thư mục cài ra ngoài `ccm/` (`core-desk/src/bridge/install.rs`, nơi cài MCP cho Codex / DeepSeek / Claude) và ghi bảng "ai ghi, trỏ vào đâu". Quy tắc: chỉ trỏ vào `ccm/bin/*` (không đổi theo kênh / thư mục cài) hoặc tự ghi lại mỗi lần mở như scheme. Test G3, G5: cài kênh vào thư mục khác, đổi kênh 3 lần, mọi file trên vẫn trỏ file tồn tại (`scripts/external-paths-check.mjs`, chạy kèm `data-snapshot`) |
| 18 | sessionStorage (D5 của R1B, Y16): prompt queue, lịch resume trong phiên | sessionStorage của page (mất khi webview đóng) | Không migrate (theo phiên, như hôm nay khi thoát app); hộp thoại "Thoát và mở" nói rõ sẽ mất (mục 3.2). Test G3: test Rust kiểm chuỗi i18n của hộp thoại (`en`, `vi`) có dòng này; E2E đổi kênh có queue chờ: hộp thoại hiện, chọn Hủy thì queue còn |

#### Bảng "ai ghi đường dẫn exe ra ngoài `ccm/`" (hàng 17, kiểm kê WP-10.4, 16/12/2026)

| # | Ai ghi (code) | Ghi vào đâu | Giá trị trỏ vào | Quy tắc / kiểm |
|---|---|---|---|---|
| E1 | `core-desk/src/bridge/install.rs:17-54` (`install`, `command_for`), nguồn exe `bridge/mod.rs:63` (hoặc `CCM_BRIDGE_BIN`), ghi `bridge/settings.rs:77` (`write_status_line`), `:151` (`write_hooks`), migrate `host-core/src/lifecycle.rs:332-346` | `~/.claude/settings.json`: `statusLine.command`, `hooks.*[].hooks[].command` | `<data>/bin/orrery-bridge[.exe]` (bản copy, `ccm/bin/`) | Duy nhất có đường dẫn exe tuyệt đối ngoài `ccm/`; đã đúng quy tắc (trỏ `ccm/bin/*`, không theo kênh hay thư mục cài). `external-paths-check` kiểm file tồn tại và nằm đúng `<data>/bin` |
| E2 | `core-desk/src/extensions/commands.rs:197`, test `:314-321` (`claude mcp add-json orrery`) | `~/.claude.json` mục MCP `orrery` | URL `${ORRERY_API:-...}/mcp` + header `${ORRERY_TOKEN:-none}`, không có đường dẫn | Không cần kiểm file; check chỉ báo nếu có `command` lạ |
| E3 | `host-core/src/mcp.rs:15,41` (`write_config`) | `<data>/orrery-mcp.json` (trong `ccm/`) | URL + env | Trong `ccm/`, không phụ thuộc kênh |
| E4 | `host-core/src/agent_env/shim.rs:61,151`, `presets.rs:111-113` | Không ghi `~/.codex/config.toml`: Codex nhận `-c mcp_servers.orrery.url=...` mỗi lần mở pane; shim ở `ccm/shell-shim` | URL + env, shim tự dò `codex` thật lúc chạy | Dòng 17 ghi "Codex `config.toml` mục MCP `orrery`" là sai với code hiện tại: không có mục nào; check vẫn đọc file để báo nếu người dùng tự thêm `command` |
| E5 | `core-desk/src/deepseek/sync.rs:408-437` | `~/.codewhale/config.toml` (`project_instruction_imports`, `lifecycle_outbox.path`), `~/.codewhale/mcp.json`, skills `SKILL.md` | `~/.codewhale/notifications/outbox.jsonl`; server MCP của người dùng gộp từ Claude | Không có đường dẫn exe của Orrery |
| E6 | Windows: `apps/shell/nsis/hooks.nsh:80`, `host-core::autostart::run_value` (WP-10.4), `apps/win/src/os/win/login.rs`. macOS: `host-core::autostart::launch_agent_*` (WP-10.4), hôm nay plugin `tauri-plugin-autostart` (`main.rs:129`) | Windows `HKCU\...\Run\Orrery` (+ `StartupApproved\Run`); macOS `~/Library/LaunchAgents/Orrery.plist` (Label `Orrery`) | Exe của kênh đang bật, kèm `--hidden` | Đổi theo kênh / thư mục cài là chủ ý (mục 3.5): tự ghi lại khi người dùng bật lại; installer chỉ ghi lại nếu mục đang trỏ thư mục cài cũ của chính kênh (`installer_may_rewrite`, `launch_agent_rewrite_if_own`); `StartupApproved` tắt thì không bật lại. Check: file đích tồn tại |
| E7 | Windows `apps/win/src/os/win/protocol.rs:4`, `os/links.rs:70-79` | `HKCU\Software\Classes\agent-monitor` (`shell\open\command`) | Exe hiện chạy | Tự ghi lại mỗi lần mở như scheme (không do check) |
| E8 | Windows `apps/win/src/os/win/appid.rs:11` | `HKCU\Software\Classes\AppUserModelId\<aumid>` | Tên hiển thị + icon của kênh | Mỗi kênh một AUMID (`Channel::aumid`), gỡ Preview không xoá của bản chính (hàng 14) |
| E9 | macOS LaunchServices theo `Info.plist` `CFBundleURLTypes` | Hệ điều hành, không phải file của app | Bundle id của bản cài sau cùng | Mọi kênh cùng scheme `agent-monitor`; link gửi cho bản đang chạy (mục 3.2) |

Kết quả kiểm kê: chỉ E1 là đường dẫn exe trong file của tool ngoài, đã trỏ `ccm/bin/*`; E6 đến E8 tự ghi lại. Mã tĩnh: `node scripts/external-paths-check.mjs --scan` (dùng lại `scanAbsExe` của `instance-matrix.mjs`, WP-10.1). Chạy thật sau khi đổi thư mục cài / đổi kênh: `node scripts/external-paths-check.mjs [--home=<home> --data-dir=<ccm>]`, `--dry` chỉ liệt kê mục tiêu.

Script `scripts/data-snapshot.mjs` (WP-10.2): chụp băm toàn bộ `ccm/` (trừ cache và socket) + danh sách mục keyring, so trước / sau mỗi lần cài, update, đổi kênh. Chạy tay trên máy chủ nhân ở G3, G5, G12.

## 5. Đóng gói, ký, update

### 5.1 Windows: cargo-packager NSIS, 2 kênh

| Hạng mục | Thiết kế |
|---|---|
| Công cụ | `cargo-packager` (NSIS) thay `tauri build --bundles nsis` (`scripts/dist-tauri.mjs:165`). Script mới `scripts/dist-native.mjs` (WP-10.5), cùng chỉ số `jobs()` (`dist-tauri.mjs:39-43`) |
| Cấu hình | `apps/win/Packager.toml` chung + biến `ORRERY_CHANNEL=preview|stable` đổi `product-name`, `identifier`, `out-dir`, icon, tên file. Sinh từ `version.json` |
| Tên file | `Orrery_Setup_<v>.exe` (chính), `Orrery_Preview_Setup_<v>.exe` (bảng 2.1); cargo-packager đặt tên mặc định khác nên đổi tên sau build. Mẫu `_` cố ý không khớp regex lỏng của 4.0 / 4.1 (`update/pick.rs:12-19`) để chúng chỉ chọn asset cầu `Orrery-Setup-4.2.N.exe` (mục 5.6); updater 4.2 sửa `pick_asset` + `update_name_ok` (`update_host.rs:74-81`) để nhận mẫu mới (WP-10.3). Tên Preview không bao giờ khớp regex của bất kỳ bản 4.x nào |
| Cấu hình chung | `apps/win/Packager.toml` + `ORRERY_CHANNEL`; exe `Orrery.exe` (chính, cùng tên Tauri để cài đè tại chỗ), `Orrery Preview.exe`; SPEC-05 mục 8 khớp theo |
| Chế độ cài | `currentUser`, cùng thư mục `%LOCALAPPDATA%\Orrery` với bản Tauri để cài đè = nâng cấp tại chỗ, đăng ký gỡ cài đặt cùng tên (khoá `Uninstall\Orrery`; Tauri bundler dùng tên sản phẩm, cargo-packager có dùng giống không là chưa kiểm, WP-10.5 kiểm trên VM sạch) |
| Cờ cài | Phải hiểu `/S --updated --force-run` mà 4.x truyền (`update_host.rs:71-73`) và test `the_silent_installer_flags_are_the_ones_the_hooks_read` (`:316-322`) |
| Hook | Dời `apps/shell/nsis/hooks.nsh` (gỡ bản Electron, giữ login, `--force-run`) sang `apps/win/nsis/hooks.nsh`. Cargo-packager có hỗ trợ hook tương đương `NSIS_HOOK_PREINSTALL` / `POSTINSTALL` hay phải dùng template tuỳ chỉnh: **chưa kiểm** (WP-10.5, bước 1). Hook thêm: đóng bản kia nếu `instance.json` còn sống (gọi `Orrery.exe --quit-running`), không ghi scheme / autostart theo mục 3.4, 3.5 |
| Gỡ cài đặt | Không xoá `%LOCALAPPDATA%\ccm` và `shell-webview` (mặc định Tauri có ô "xoá dữ liệu app", kiểm lại hành vi ở cargo-packager); xoá mục Run nếu nó trỏ vào thư mục này |
| WebView2 | Vẫn cần cho Browser pane (webview lâu dài duy nhất, C3, C9) và instance Vue fallback tới P12 (V1-3). Installer giữ `downloadBootstrapper` im lặng như hiện nay (`tauri.release.json` `webviewInstallMode`); app kiểm runtime khi lần đầu mở webview và hiện hướng dẫn nếu thiếu |
| Tài nguyên đi kèm | `orrery-core.exe`, `orrery-bridge.exe` (sidecar, hiện ở `externalBin`), `layout-daemon/ccm-project-model.gradle`, `apk/orrery-remote.apk` + `version.txt` (`tauri.release.json` `resources`, `dist-tauri.mjs:103-125` `stageApk` kiểm chữ ký APK). Giữ nguyên bước `stageApk` |
| Kích thước | Cảnh báo > 70 MB như hôm nay (`SETUP_MAX_MB`, `dist-tauri.mjs:13`); bản 4.0.0 là 19 MB (git log `1dfafbba`) |

**Không ký Authenticode** (chủ nhân chốt ANSWERS-R3 C17; F3): bỏ Azure Trusted Signing, không mua chứng chỉ OV / EV; `Orrery*.exe` và installer không có chữ ký, như bản Tauri hôm nay. Hệ quả: SmartScreen hiện "Windows protected your PC" ở lần cài tay (có thể lặp lại với mỗi bản mới tới khi đủ uy tín tải), AV có thể cách ly `orrery-core.exe`. Hướng dẫn trong README, trang Releases, release notes: bấm "More info" rồi "Run anyway"; chỉ tải từ GitHub Releases chính thức, so SHA-256 ghi trên trang release; AV chặn thì thêm ngoại lệ thư mục cài. Update tự động vẫn an toàn vì cargo-packager-updater kiểm chữ ký gói bằng khoá riêng của ta (mục 5.2, không phải Authenticode) trước khi chạy installer. CI chỉ build (C16), không bước ký Authenticode. Test G5: VM Windows sạch, tải installer bằng trình duyệt, làm theo hướng dẫn, chụp ảnh hộp SmartScreen cho tài liệu.

### 5.2 Windows: cargo-packager-updater

| Hạng mục | Thiết kế |
|---|---|
| Vai trò | Thay phần **tải + kiểm + chạy installer** của `core-desk/src/update/{download.rs, github.rs}` và `update_host.rs`; giữ nguyên máy trạng thái UI `ccm:update-*` (`core-desk/src/update/mod.rs:55-99`) để Settings và `ui-api` không đổi |
| Khoá ký | Cặp khoá `cargo packager signer generate`; khoá bí mật là secret CI `ORRERY_UPDATER_KEY` (+ mật khẩu); khoá công khai nhúng trong `Packager.toml` và `host-core::update`. Kênh Preview và chính dùng **2 cặp khoá khác nhau** (lộ khoá Preview không ảnh hưởng bản chính). Preview chỉ tin khoá Preview, nên mục "chuyển sang bản chính" trong feed Preview trỏ installer chính nhưng **chữ ký feed làm bằng khoá Preview** (R1B-24); test: chữ ký khoá chính bị Preview từ chối, entry ký khoá Preview được nhận (WP-10.11) |
| Endpoint | JSON tĩnh `latest.json` ở mục 5.4; tuỳ biến theo `Channel::current()` |
| Kiểm | Chữ ký của cargo-packager-updater **và** `sha256` hiện có (`update/pick.rs:8`, `github.rs` `parse_digest`) làm lớp thứ hai: chỉ nhận khi cả hai đúng |
| Giữ lại | Sao lưu `pre-update` (`update_host.rs:232-235`), ghi `pending` văn bản chưa lưu (`:236-241`), `shutdown()` trước khi chạy installer (`:244-247`), kiểm tên file + thư mục `updates/` (`update_host.rs:84-92`, test `:350-376`) |
| Chi tiết chưa kiểm | Cách cargo-packager-updater truyền tham số cho NSIS (`/S`, `--updated`, `--force-run` hay `/P /R`), cơ chế khởi động lại sau cài; WP-10.6 bước 1 đọc mã nguồn bản đang pin, nếu thiếu thì giữ `launch()` hiện tại (`update_host.rs:201-226`) và chỉ dùng thư viện để tải + xác thực |

### 5.3 macOS: dmg, ký ad-hoc, updater tự viết

Chủ nhân chốt **không đăng ký Apple Developer** (ANSWERS-R3 C18): giữ ký ad-hoc, không notarize, **không dùng Sparkle 2** (Sparkle cần Developer ID); giữ updater tự viết hiện tại (`apps/shell/src/update_host.rs:52-69`, `ditto` + xoá quarantine) port sang native. SPEC-06 mục 9 là phần mac khớp theo.

| Hạng mục | Thiết kế |
|---|---|
| Build | Xcode archive (XcodeGen, SPEC-06) cho `arm64` và `x86_64` riêng; **giữ 2 dmg theo arch** như `TARGETS.mac` (`dist-tauri.mjs:19-22`), vì updater 4.x chọn theo arch (`pick.rs:15`). Gộp universal chỉ sau khi hết bản 4.x |
| Ký | Ad-hoc như hôm nay (`signingIdentity: "-"`, `hardenedRuntime: false`, `tauri.release.json:34-37`): `codesign --force --sign -` sidecar `orrery-core`, `orrery-bridge` rồi app, không `--deep`, không entitlements hardened runtime |
| Notarize | Không (C18). Gatekeeper chặn lần mở đầu khi cài tay: hướng dẫn chuột phải > Open, macOS 15 trở lên dùng System Settings > Privacy & Security > "Open Anyway", báo "bị hỏng" thì `xattr -dr com.apple.quarantine "/Applications/Orrery.app"` (SPEC-06 mục 9.3); kèm `Mở lần đầu.txt` trong dmg, README, release notes |
| Tên | `Orrery.app` (chính), `Orrery Preview.app`; dmg `Orrery_<v>_<arch>.dmg` / `Orrery_Preview_<v>_<arch>.dmg` (bảng 2.1, mục 5.6) |
| `Info.plist` | `LSMinimumSystemVersion=15.0`, `CFBundleURLTypes` scheme `agent-monitor`, giữ `NSLocalNetworkUsageDescription` + `NSBonjourServices` (`apps/shell/Info.plist`), `OrreryChannel`; không có khoá `SU*` |
| Updater | Port `update_host.rs` + `core-desk/src/update/*` vào `host-core::update` (dùng chung Windows phần kiểm feed / chữ ký); cài mac giữ đúng cách hôm nay: tải dmg, `hdiutil attach`, `ditto` sang `.ccm-new`, `xattr -dr com.apple.quarantine`, `hdiutil detach`, `confirmQuit`, thay app, `open`. Settings > Update giữ máy trạng thái `ccm:update-*` |
| Kiểm gói | Chữ ký Ed25519 bằng khoá updater của kênh (cùng định dạng khoá cargo-packager-updater của Windows, mục 5.2; **2 khoá** cho Preview và chính) **và** `sha256`; chỉ nhận khi cả hai đúng. Không có notarize nên đây là lớp duy nhất chứng minh gói do ta phát hành |
| Keychain | Chữ ký ad-hoc gắn designated requirement với cdhash nên **mỗi bản mới** (update, Preview) bị Keychain coi là app khác: hỏi mật khẩu đăng nhập lần đầu đọc mục `safe-storage-key`. Bắt buộc vault đã sửa (mục 4.3) để từ chối không sinh khoá mới; release notes mỗi bản ghi "Hộp hỏi Keychain sau update là bình thường, chọn Always Allow"; test máy thật mục 4.3 |
| Chuyển kênh | Updater không `ditto` đè app khác bundle id: Preview (id `...preview`) **không** tự nâng lên bản chính; mục 5.7 |

### 5.4 Nơi host bản build và feed

Hiện tại: binary và release notes trên GitHub Releases của `JLSoft-Together/Orrery`; app đọc `api.github.com/.../releases/latest` (`update/github.rs:11`) và chỉ tải từ `github.com` hoặc `*.githubusercontent.com` (`github.rs:51-62`, `is_allowed_download`); release do `release.yml` (`gh release create --latest`) đăng từ artifact của `desktop.yml`; notes lấy từ `.planning/RELEASE-<version>.md` mục `## Tiếng Việt` (`desktop.yml` bước Create release).

Thiết kế: **không thêm hạ tầng**. Mọi thứ vẫn là asset trên GitHub Releases.

| Feed | Vị trí | Dùng bởi |
|---|---|---|
| `releases/latest` (API) | như hôm nay | Tauri 4.x (cả 4.0 / 4.1 / 4.2) |
| `https://github.com/JLSoft-Together/Orrery/releases/download/feed-stable/latest.json` | release cố định tag `feed-stable`, asset ghi đè mỗi lần phát hành | Bản chính 5.x (Win và mac cùng `latest.json`, mục `windows-x86_64`, `darwin-aarch64`, `darwin-x86_64`) |
| `.../releases/download/feed-preview/latest.json` | tag `feed-preview` | Preview, chỉ tới G5 rồi giữ mục chuyển sang bản chính 90 ngày (C13, mục 5.7) |

- URL `releases/download` không dùng API nên không dính rate limit 60 lần / giờ / IP của `api.github.com`.
- `is_allowed_feed` (`github.rs:46-48`) hiện chỉ nhận host `api.github.com`; mở thêm `github.com` đường dẫn `/<repo>/releases/download/feed-*/` (WP-10.3), giữ nguyên danh sách tải.
- Workflow `feed.yml` mới ghi lại asset feed **sau khi** release chính ra và sau bước kiểm băm (không bao giờ trước), kèm lệnh "yank" (đẩy lại feed về bản trước) cho mục 7.
- Release `feed-stable` / `feed-preview` **luôn** `prerelease: true`, không bao giờ `--latest`, để `releases/latest` của 4.x không bao giờ trả tag `feed-*` (tag này không qua `parse_version`, `semver.rs:4-10`, updater 4.x sẽ im lặng không thấy bản mới) (R1B-11). Test sau mỗi release (WP-10.10): `gh api repos/JLSoft-Together/Orrery/releases/latest` phải trả `vX.Y.Z`; unit 4.x: tag lạ không làm hỏng máy trạng thái update.
- Đây là sơ đồ feed duy nhất cho cả Windows và mac (R1A-35); SPEC-05 mục 8.3 và SPEC-06 mục 1.3, 9.4 trỏ về đây. Không dùng `orrery.jinvu.vn`, không dùng `latest-win.json` / tag `preview-latest`.
- `latest.json` có `version`, `minOs` (`{"windows":"10.0.17763","macos":"15.0"}`), `notes`, `pubDate`, nền tảng + chữ ký, và trường tuỳ chọn `rollback: true` (mục 7). 4.2.x đọc `minOs` ở `releases/latest` qua dòng `<!-- min-macos: 15 -->` ở đầu notes (4.0 / 4.1 không biết dòng này).

### 5.5 Chuyển user Windows từ 4.x lên 5.0

Đường: bắt buộc qua 4.2 như mac (mục 5.6, X11): updater 4.0 / 4.1 thấy `v5.0.0`, không có asset tên exact `Orrery-Setup-5.0.0.exe`, rơi xuống regex lỏng `^Orrery-Setup-...\.exe$` (`pick.rs:13`) và cài asset cầu `Orrery-Setup-4.2.N.exe`; 4.2.N chạy migrate prefs, rồi updater 4.2 (biết tên mới) tải installer 5.0, chạy `/S --updated --force-run` (F1). Lý do áp cho cả Windows: chắc chắn có `prefs.json` và bản vault đã sửa trước 5.0. Việc cần đảm bảo:

1. Tên asset đúng mẫu (mục 5.1, 5.6), có `digest` sha256 (GitHub tự thêm khi upload qua API; nếu không, 4.x vẫn cài nhưng bỏ kiểm, kiểm tra ở WP-10.10).
2. Installer 5.0 cài đè thư mục `%LOCALAPPDATA%\Orrery`: file Tauri cũ (`Orrery.exe` Tauri, `resources\web`) bị thay hoặc xoá; hook dọn thư mục `resources\web` cũ (chỉ sau khi 5.0 chạy lần đầu thành công để rollback được, mục 7).
3. Giữ `%LOCALAPPDATA%\ccm` (không bao giờ nằm trong thư mục cài).
4. Tự chạy lại (`--force-run`, `hooks.nsh`) và bản 5.0 làm migrate lần cuối nếu `prefs.json` thiếu (mục 4.4).
5. Từ 5.0 trở đi updater là cargo-packager-updater; cùng installer, nên bản 5.0 mở feed `feed-stable`.
6. Windows không có cổng OS tối thiểu bất ngờ như macOS (F6): `minOs` Windows cao nhất đang cần là Windows 10 1809 cho DX11 + WebView2 (chưa kiểm yêu cầu của gpui rev đã pin; SPEC-05).

### 5.6 Chuyển user macOS từ updater 4.x sang updater native, và cổng macOS 15

Chốt X11: **bắt buộc đi qua 4.2** trên cả 2 nền tảng. Nguy cơ F6: 4.0 / 4.1 trên macOS 11 đến 14 không biết `minOs`, nếu thấy dmg 5.0 sẽ `ditto` đè app chạy tốt bằng app không mở được (`update_host.rs:52-69`, `:154-184`); user lâu không mở app thì cổng thời gian không chặn được (R1B-05). Thiết kế asset cầu:

1. Release `v5.0.0` (và mọi `v5.x` tới khi bỏ hỗ trợ nâng cấp trực tiếp từ 4.0 / 4.1) đính kèm **asset cầu** của bản 4.2 mới nhất, tên theo mẫu cũ: `Orrery-4.2.N-arm64.dmg`, `Orrery-4.2.N-x64.dmg`, `Orrery-Setup-4.2.N.exe`.
2. Asset của chính 5.x đặt tên **không khớp** regex lỏng của 4.0 / 4.1 (`pick.rs:12-19`: mac `^Orrery-[A-Za-z0-9_.-]+-<arch>\.dmg$`, Win `^Orrery-Setup-[A-Za-z0-9_.-]+\.exe$`) nhưng vẫn qua `update_name_ok` của 4.2 đã sửa: `Orrery_5.0.0_arm64.dmg`, `Orrery_Setup_5.0.0.exe` (dấu `_`, bảng 2.1). Tên exact `Orrery-5.0.0-<arch>.dmg` / `Orrery-Setup-5.0.0.exe` **không** có trong release, nên `pick_asset` của 4.0 / 4.1 rơi xuống regex lỏng và chỉ khớp asset cầu 4.2.N.
3. 4.0 / 4.1 cài 4.2.N (cùng đường `ditto` / NSIS như hôm nay). 4.2.N mở: chạy migrate prefs (mục 4.1), kiểm `minOs` (đọc `<!-- min-macos: 15 -->` ở notes): máy thấp hơn thì dừng ở 4.2, hiện "Bản mới cần macOS 15"; đủ thì updater 4.2 chọn asset tên mới (`pick.rs` của 4.2 biết mẫu `Orrery_<v>_<arch>.dmg`, `Orrery_Setup_<v>.exe`) và lên 5.0.
4. Cổng thời gian vẫn giữ để giảm rủi ro: `v5.0.0` chỉ đặt `latest` khi 4.2.x đã là `latest` ≥ N ngày, N = **45 ngày** (chủ nhân chốt C15; Q3). Hiện không có telemetry (app local-only) nên không đo được tỷ lệ 4.2.
5. App 5.0 có `LSMinimumSystemVersion=15.0`; người đã ở 4.2 trên macOS < 15 không bao giờ bị ghi đè.
6. Giữ `webstorage.rs` (bộ đọc LevelDB, dời vào `host-core::prefs_boot`) và lớp tương thích single instance tới khi bỏ hỗ trợ nâng cấp trực tiếp từ 4.0 / 4.1 (mục 6.1).
7. Test: `release-assets-check.mjs` (WP-10.10) chạy `pick_asset` của tag `v4.0.0`, `v4.1.0`, 4.2.N và HEAD trên danh sách asset thật trước khi publish: 4.0 / 4.1 phải ra asset cầu 4.2.N, 4.2 phải ra asset 5.0 đúng arch, không bao giờ ra tên có `Preview`. E2E VM macOS 14 và 15, Windows 10: 4.0.11 tự lên 4.2.N rồi (macOS 15 / Windows) lên 5.0, `data-snapshot` trước / sau; VM macOS 15 sạch SIP bật ghi mọi hộp thoại hệ thống khi app ad-hoc 4.2 lên bản native ad-hoc 5.0 (Gatekeeper, App Management, Keychain hỏi lại vì cdhash đổi; R1B-25, C18).

Đường: sau khi đã ở 4.2, updater 4.2 tải dmg 5.0, gắn dmg, `ditto` app đè `Orrery.app`, mở. App phải tên `Orrery.app`; từ đó updater native (port `update_host.rs`, mục 5.3) nhận, cùng cách `ditto` + xoá quarantine.

### 5.7 G5: Preview thay bản chính, rồi dừng Preview

Chủ nhân chốt **dừng Preview sau khi thay bản chính** (ANSWERS-R3 C13): sau G5 bỏ kênh Preview, P6 đến P11 phát thẳng bản chính (`v5.N.0`), không còn tag `preview-v*`, không ghi `feed-preview` nữa trừ mục chuyển ở bước 2.

| Bước | Hành động |
|---|---|
| 1 | G5 đạt (C15 trên cả 2 nền tảng). Phát hành `v5.0.0` với cùng commit của `preview.K` cuối, kênh `stable` |
| 2 | Đẩy bản Preview cuối `preview.K+1` chỉ để hiện hộp thoại "Orrery 5.0.0 đã ra, Orrery Preview ngừng phát hành. Chuyển sang bản chính?"; đây là bản Preview cuối cùng |
| 3 | Windows: nút tải installer 5.0.0 qua cargo-packager-updater (entry trong feed Preview ký bằng khoá Preview, R1B-24) rồi chạy `--updated`; hook installer gỡ `Orrery Preview` (`Uninstall\Orrery Preview`), trỏ lại mục Run từ Preview sang `Orrery` (C28), giữ data |
| 4 | macOS: mở dmg bản chính trên GitHub + hướng dẫn kéo vào Applications; sau khi bản chính chạy lần đầu, hỏi "Gỡ Orrery Preview?" rồi chuyển `Orrery Preview.app` vào Thùng rác; LaunchAgent trỏ lại bản chính (C28). Updater tự viết không `ditto` đè app khác bundle id (5.3) |
| 5 | Nếu cả 2 đang cài, vẫn an toàn: khoá chung (mục 3). Bản chính mở lần đầu thấy `Orrery Preview` còn cài thì gợi ý gỡ (1 lần, có nút "Để sau"), không tự xoá |
| 6 | Feed Preview giữ mục chuyển sang bản chính thêm 90 ngày rồi đóng; Preview cũ vẫn chạy được nhưng báo "Đã ngừng, dùng Orrery". `forceWeb` sau G5 chỉ còn ở build debug (SPEC-07 mục 6.1) |

P6 đến P11: mỗi nhóm port xong qua cổng G6 đến G11 thì phát hành thẳng `v5.N.0` trên `feed-stable`; route mới chưa ổn chỉ thử ở build debug / QA của agent và máy chủ nhân (C31), không qua kênh phát hành riêng.

## 6. Lộ trình cắt Tauri ở P12

Điều kiện bắt đầu: G11 đạt, và 2 bản chính liên tiếp không có lỗi route native phải mở lại bản web (từ G5 `ccm.native.forceWeb` chỉ còn ở build debug, C13; SPEC-07 W10).

### 6.1 Danh sách gỡ

| Nhóm | Gỡ | Căn cứ |
|---|---|---|
| Crate Tauri | `tauri`, `tauri-build`, `tauri-plugin-{single-instance,deep-link,autostart,notification,dialog,opener}` (`apps/shell/Cargo.toml:18-20` và cùng nhóm; `main.rs:182-196`) | thay bởi `core-instance`, scheme / autostart native, notification native |
| Lớp tương thích 4.0 / 4.1 | mutex `dev.ccm.monitor-sim` + cửa sổ `-sic` (Win), socket `/tmp/dev_ccm_monitor_si.sock` (mac) trong `apps/win` / `apps/mac`; asset cầu 4.2.N trong release; bộ đọc LevelDB `host-core::prefs_boot` | **Chỉ** khi chủ nhân quyết bỏ hỗ trợ nâng cấp trực tiếp từ 4.0 / 4.1 (X11), có thể muộn hơn P12; không gỡ cùng đợt cắt Tauri nếu chưa quyết |
| `apps/shell` phần keo | `window.rs`, `ccm.rs`, `guest*.rs/js`, `webview.js`, `header.js`, `tray*.rs`, `badge.rs`, `attention.rs`, `menu_toast.rs`, `toast.rs`, `notice.rs`, `native.rs`, `shot.rs`, `mac_menu.rs`, `mac_note.rs`, `mac_move.rs`, `drop_paths.rs`, `folder_pick.rs`, `lifecycle.rs` phần vỏ, `main.rs` (R0 mục 3 nhóm b) | logic thuần đã dời `host-core` ở P1 (SPEC-01) |
| Config Tauri | `apps/shell/tauri.conf.json`, `tauri.release.json`, `capabilities/`, `permissions/`, `gen/` | |
| Shim | `apps/shell/shim/`, `apps/shell/src/shim.js`, `scripts/gen-desk-shim.mjs` | R0 mục 2 |
| E2E CDP | `apps/shell/e2e/*.cjs`, `apps/shell/src/e2e_cdp.{rs,js}`, `CCM_E2E_CDP_PORT` | thay bằng E2E bridge (SPEC-09) |
| `apps/web` | Toàn bộ phần app desktop (SPEC-07 WP-07.14); không còn `widgets.html` vì Layout / Flutter preview và Disk treemap / sunburst đã native (C3, C9), chỉ Browser pane là webview | |
| Web phụ thuộc | `xterm*`, `codemirror*`, `@codemirror/*`, `lezer`, `shiki`, `lottie-web`, `three`, `pixi`/Office (`packages/habblaud`), Map / Quỹ đạo, Pinia, vue-i18n phần UI chính | C1, C4 |
| Packages | `packages/habblaud`; `packages/mist-tokens` giữ làm nguồn xuất token (SPEC-04) hoặc chuyển thành JSON | |
| Bản Electron cũ | `legacy.rs`, `vault.rs` `LEGACY`, hook gỡ Electron trong NSIS | Sau 5.0 + 6 tháng: ai còn Electron đã lên 4.x. `webstorage.rs` **không** gỡ ở đây: phần đọc LevelDB đã dời vào `host-core::prefs_boot` và giữ theo dòng "Lớp tương thích 4.0 / 4.1" (X11) |
| Script / CI | `scripts/dist-tauri.mjs` (→ `dist-native.mjs`), `desktop.yml` (job mới win / mac native), npm script `dist:*`, `shell:dev`, `e2e -w @ccm/shell`, `qa-fast.mjs` nhánh `apps/web` + `shell` | |
| Cờ strangler | `embed=app` / `embed=root` / `chrome=none`, route nội bộ `view:` / `panes` / `dialog:`, `EmbedRoot.vue`, router fallback, `ccm.native.forceWeb` (1 instance fallback, không có pool) | SPEC-07 W7, W10, W11 |

Giữ: `apps/core` toàn bộ, `apps/mobile`, `apps/relay`, `apps/layout-daemon`, `packages/shared` (type dùng bởi relay / mobile), `.planning/site`.

### 6.2 Thứ tự gỡ (mỗi bước một PR, sau mỗi bước chạy đủ L0 đến L2 trên máy)

1. Tắt route web: `routes.json` mọi route `native`, xoá `forceWeb` (còn webview chỉ cho Browser pane).
2. Gỡ `EmbedRoot`, `embed=app` / `embed=root` / `chrome=none`, route nội bộ, `shim.js` bridge `window.ccmDesktop` cho trang UI; không còn trang web nào của app cần bridge (C3, C9).
3. Gỡ E2E CDP + shim + `gen-desk-shim.mjs`; `npm run qa` bỏ nhánh Tauri.
4. Gỡ phụ thuộc web nặng (xterm, CodeMirror, shiki, lottie, three, habblaud) + test web liên quan; giữ `vitest` cho `packages/shared`.
5. Gỡ `apps/shell` (vỏ Tauri) khi `apps/win` và `apps/mac` build đủ; workspace `Cargo.toml` bỏ thành viên.
6. Gỡ `tauri.*.json`, `capabilities`, plugin trong `Cargo.lock`.
7. Gỡ code Electron cũ (`legacy.rs`) và ghi `prefs.legacyPurged` (mục 4.4). Bộ đọc LevelDB và lớp tương thích single instance chỉ gỡ khi chủ nhân quyết bỏ đường 4.0 / 4.1 trực tiếp (X11).
8. Cập nhật tài liệu (mục 8), `docs/env.md` bỏ biến chỉ Tauri.

### 6.3 Kiểm sau gỡ (không còn dependency)

| Kiểm | Lệnh / test |
|---|---|
| Cargo | `cargo tree -i tauri` trong `apps/win`, `apps/core`, workspace mac (FFI): báo "did not match any packages"; không dùng `cargo build` làm bằng chứng |
| Cargo plugin | `cargo tree -e normal` không chứa `tauri-plugin-*`, `wry` chỉ qua `WebHost` |
| npm | `npm ls xterm @codemirror/state shiki lottie-web three` rỗng ở bản native |
| Nhị phân | `strings` / `findstr` không có `__TAURI_INTERNALS__`, `tauri://` (script `scripts/check-no-tauri.mjs`, WP-10.12) |
| Workflow | `rg -n "tauri|gen-desk-shim|dist-tauri" .github scripts package.json` rỗng |
| Chạy | `npm run qa` xanh, smoke native trên 2 máy, soak 8 giờ đạt C15 (G12) |

## 7. Rollback

| Mốc | Sự cố | Đường quay lại | Dữ liệu |
|---|---|---|---|
| 4.2.0 | Migrate prefs lỗi | Gỡ `prefs.json` rồi mở lại (mode import lần nữa) hoặc dùng `backups/prefs-import-*.json`; về 4.1.x qua tay (localStorage còn) | Không mất (mục 4.1) |
| Preview | Preview lỗi | Thoát Preview, mở bản chính Tauri (khoá chung cho phép); Preview không đổi data ngoài `prefs.json` v1 và `ccm.native.*` | Giữ |
| Preview (tới G5) | Một route native lỗi | Bật `ccm.native.forceWeb=<route>` trong Settings > Diagnostics (chỉ Preview và build debug, SPEC-07 W10), route đó quay lại webview | Giữ |
| Feed Preview | Bản preview hỏng | `feed.yml` chế độ yank: đẩy `latest.json` về bản trước; release hỏng đánh dấu draft | |
| 5.0.0 | Lỗi nghiêm trọng sau G5 | (1) yank feed `feed-stable` về bản 5.x trước hoặc bản mới sửa; (2) đặt lại `latest` về `v4.2.N` chỉ cứu người **còn ở 4.x** (updater 4.x nhận lại); (3) người đã ở 5.0: `is_newer` không hạ cấp (`semver.rs:26-28`), nên hoặc feed đánh dấu `rollback: true` trỏ installer 4.2.N (chủ nhân chốt C16: **không** tự hạ cấp; cờ `rollback` không làm; R1B-13), hoặc hướng dẫn cài tay 4.2.N; prefs v1 tương thích (4.5) | Giữ |
| 5.0.0 mac bị ghi đè lỗi | Máy macOS thấp | Tải tay 4.2.N dmg; `ccm/` không bị đụng | Giữ |
| 5.x trước P12 | Lỗi native lớn | Không còn Preview (C13) và bản chính không đọc `forceWeb`: yank `feed-stable` về 5.x trước, sửa rồi phát bản mới; `forceWeb` chỉ dùng ở build debug để dò lỗi | Giữ |
| P12 | Cắt Tauri hỏng | Tag `pre-tauri-cut` trên git; 5.(N-1) vẫn nằm trong feed | Giữ |

Nguyên tắc: không bước nào xoá dữ liệu cũ trước khi có 1 bản kế tiếp chạy ổn (resources web cũ, localStorage, `shell-webview`, backup `prefs-import-*`).

Kế hoạch quay lui sau G5 (R1A-21):
- Giữ 1 bản Tauri **4.2.N "rollback"** luôn có trên trang release (cũng là asset cầu mục 5.6), đọc được `prefs.json` do native ghi.
- Native không đổi định dạng key cũ tới P12 và tới khi hết 90 ngày (mục 4.5); key riêng native chỉ dùng tiền tố `ccm.native.*`.
- Test VM (WP-10.14): 5.0 về 4.2.N bằng cả 2 đường (feed `rollback` nếu chủ nhân chọn, và cài tay NSIS Tauri đè bản cargo-packager: khoá uninstall, shortcut, AUMID, Run), `data-snapshot` trước / sau, 4.2 đọc `prefs.json` v1 bằng TS reader, file mới của native bị 4.2 bỏ qua.

## 8. Cập nhật tài liệu

| Tài liệu | Việc | Khi nào |
|---|---|---|
| `CLAUDE.md` | Mục "What this is", "Commands" (`dist:*`, `qa`), "Architecture" (thêm `apps/win`, `apps/mac`, `core-instance`, `core-prefs`), nêu kênh Preview và khoá một bản, đổi tên khi P12 | P3 sơ bộ, P12 hoàn chỉnh |
| `docs/env.md` | Thêm `ORRERY_CHANNEL`, `ORRERY_E2E_NO_SINGLE`, `ORRERY_E2E_*`; đánh dấu biến chỉ Tauri | P1, P3, P12 |
| `docs/features-history.md` | Mục mới "v119 prefs sang Rust" (4.2.0), "v120 kênh Preview", "v121 native thay bản chính" (đánh số theo mục cuối file hiện tại, chưa kiểm số tiếp theo) | mỗi mốc phát hành |
| `docs/claude-code-integration.md` | §11w deep link (bản nào nhận, forward qua ctl), mục thông báo macOS với app native ký ad-hoc (kết quả đo WP-06.9, C18), reply trên notification (ngoại lệ #10) | P3, G5 |
| `docs/core-principle.md` | Ngoại lệ #10 (reply gõ chữ trên notification, C6) main đã thêm; spec này không thêm ngoại lệ nào khác. `quit` qua ctl không gửi prompt vào agent | |
| `docs/` mới `release-process.md` | Quy trình kênh, feed, ký, yank (thay phần phát hành rải rác) | P3 |
| `.code_index/` | `lookup.md` thêm `core-instance`, `core-prefs`, `host-core::update`; module file mới cho `apps/win`, `apps/mac`; 1 dòng `_meta.md`; `node scripts/index-check.mjs` | mỗi WP |
| `.planning/RELEASE-<v>.md` | Mỗi bản có mục `## Tiếng Việt` (workflow đọc, `desktop.yml`); Preview cũng viết notes ngắn; 4.2.0 có đoạn về prefs + macOS 15 sắp tới | mỗi bản |
| Trang What's new | Hiện đọc từ `ccm.whatsNew.seen` + notes (`apps/web/src/core/stores/ui.ts`, i18n `whatsNew`, chưa kiểm chi tiết); native đọc cùng khoá, thêm mục Preview "Bạn đang dùng Orrery Preview" | P3 |
| `.planning/site` | Trang tải xuống thêm Preview | P3 |

## 9. Gói việc WP-10.x

Cỡ: S ≤ 2 ngày, M 3 đến 6 ngày, L > 6 ngày (thang chung SPEC-05 / 06). Mọi WP: không comment trong code (rule chủ nhân; giao subagent phải ghi rule này trong prompt), cập nhật `.code_index/`. Không tự build bản phát hành (Preview / stable, ký): WP nêu lệnh để chủ nhân chạy; build debug / QA và E2E nhóm WP thì agent tự chạy (C31).

Cột chuẩn (RESOLUTIONS-R3 Z4): `phase` theo PLAN mục 4; `máy`: `win` = máy Windows, `mac` = máy Mac, `any` = máy nào cũng được, `win, mac` = 2 nửa, mỗi nửa làm trên máy của nó, 2 nửa được lệch nhau max 1 phase (ANSWERS-R3 C34), WP đóng khi cả 2 nửa xong. Cột `xong khi` tách 2 dòng (Z2): **Agent tự kiểm** là lệnh agent tự chạy và đọc kết quả (`cargo test -p`, test script Node, `actionlint`), chỉ chạy đúng lệnh ghi trong ô; **Cổng kiểm** là cài trên VM / máy thật, phát hành, ma trận, QA tay, chạy khi đóng cổng theo SPEC-09 (người chạy ghi trong ô). Agent được tự build debug / QA và chạy E2E nhóm của WP mình trong giới hạn 90% CPU / RAM (ANSWERS-R3 C31, riêng dự án này); không build phát hành, không ký, không publish. Ô `phụ thuộc` chỉ chứa id WP hoặc cổng `G<n>`. Câu `winsign`, `apple`, `bundle`, `feed`, `downgrade`, `fixtures` đã chốt (C17, C18, C14, C19, C16, C30).

| id | phase | máy | tên | file chạm | bước | test | xong khi (agent / cổng) | phụ thuộc | size |
|---|---|---|---|---|---|---|---|---|---|
| 10.0 | P1 | any | (thuộc SPEC-01 WP-01.V) | xem WP-01.V | **Xem SPEC-01 WP-01.V** (chủ WP, R2B-20, Y11); mục 4.3 của spec này là yêu cầu phát hành (có trong 4.2.0 muộn nhất, trước mọi bản đổi chữ ký) + test máy thật ở WP-10.4 | xem WP-01.V | xem WP-01.V | xem WP-01.V | - |
| 10.1 | P1 | win, mac | `core-instance`: khoá + ctl + tương thích | `apps/core/crates/core-instance/*` (mới, gồm `compat`), `apps/shell/src/{main.rs,links.rs,lifecycle.rs}`, `scripts/instance-matrix.mjs` | 1. Crate `acquire`, `Peer`, handle không kế thừa. 2. Tauri 4.2 gọi `acquire` trước `Prefs::open`, ghi `instance.json` (không có mục PTY, Y2), nghe ctl. 3. `quit` đi `quit_prompt`. 4. Giữ plugin single-instance song song. 5. Lớp tương thích mutex / socket plugin cho native, bộ lọc đối số chung + kiểm uid socket mac (mục 3.1, dùng ở SPEC-05 / 06). 6. Thứ tự khởi động: lấy khoá, spawn `orrery-core` mới, rồi ghi `instance.json` (mục 3.1; PTY đóng cùng app thuộc SPEC-01 WP-01.17) | Unit (2 process thử khoá), `declined`, token sai, stale file, khoá nhả khi app chết, `instance_json_has_no_pty_field`, `compat_socket_rejects_other_uid`, `compat_args_filter`; E2E: mở lần 2 thấy `show`; `e2e_isolated` bỏ qua. Ma trận `scripts/instance-matrix.mjs` trên VM Win + mac: ở **G3** {4.0.11, 4.1.0, 4.2.N, Preview}, từ **G5** thêm 5.0 (R2B-13) x thứ tự mở (A trước, B trước, cùng lúc) x kiểu mở (icon, deep link, autostart `--hidden`), thêm dòng "crash Preview rồi mở 4.2 / 5.0" (pane khôi phục bằng `--resume`); kỳ vọng đúng 1 process giữ data dir, link tới đúng bản, không ai bind lại 4317 (R1B-03) | **Agent tự kiểm:** `cargo test -p core-instance -j 4` xanh trên máy Windows và máy Mac; `cargo test --locked -j 4` trong `apps/shell` xanh; `node scripts/instance-matrix.mjs --dry` liệt kê đủ tổ hợp.<br>**Cổng kiểm (G3, G5; chủ nhân hoặc agent theo `agentBuild`):** 4.2.0 ghi `instance.json`; E2E mở lần 2 thấy `show`; ma trận trên VM Win + mac đạt ở G3 và G5 | WP-01.10, WP-01.17 | M |
| 10.2 | P1 | any | Phát hành 4.2.0 prefs | `scripts/data-snapshot.mjs` (mới), `scripts/data-snapshot.test.mjs`, `.planning/RELEASE-4.2.0.md`, `docs/*` | 1. Script băm `ccm/` + keyring + 4 mục mới của checklist 4.6 (bridge, `pending.json`, AUMID, TCC). 2. Checklist cổng thời gian (4.1 bước 7). 3. Prefs flush / `rev` theo key / panic hook `try_lock` / > 4 MB (4.1 bước 8 đến 10). 4. Notes có mục `## Tiếng Việt` | test Node `data-snapshot` với thư mục giả; `data-snapshot` trước / sau trên máy chủ nhân | **Agent tự kiểm:** `node --test scripts/data-snapshot.test.mjs` xanh; RELEASE-4.2.0.md đủ mục.<br>**Cổng kiểm (G1, chủ nhân):** 4.2.0 phát hành; `data-snapshot` trước / sau trên máy chủ nhân không lệch; mục 4.6 hàng 1 đến 3 đạt | WP-02.5, WP-01.V, WP-10.1, WP-10.3 | S |
| 10.3 | P1 | any | Updater 4.2 hiểu prerelease, `minOs`, tên asset 5.x, feed nới | `apps/core/crates/core-desk/src/update/{semver.rs,github.rs,core.rs,pick.rs,tests.rs}`, `apps/shell/src/update_host.rs` | 1. `parse_version` giữ `-preview.N`, `compare` có thứ tự pre. 2. Đọc `<!-- min-macos -->`. 3. `is_allowed_feed` nhận `github.com/.../download/feed-*`. 4. `pick_asset` + `update_name_ok` nhận mẫu `Orrery_<v>_<arch>.dmg`, `Orrery_Setup_<v>.exe` (mục 5.6), ưu tiên chúng hơn mẫu cũ khi version ≥ 5 | `semver` bảng chân trị: `5.0.0-preview.9 < 5.0.0`, `preview.2 < preview.10`; tên asset cả 2 mẫu; `minOs` | **Agent tự kiểm:** `cargo test -p core-desk -j 4 update` xanh; `cargo test --locked -j 4` trong `apps/shell` xanh.<br>**Cổng kiểm (G1):** bản 4.2.0 mang theo (chủ nhân phát hành) | không | M |
| 10.4 | P3 | win, mac | Danh tính kênh + đường dẫn ngoài | `apps/core/crates/host-core/src/{channel,autostart}.rs` (mới), `scripts/version.mjs`, `scripts/external-paths-check.mjs` (mới), icon Preview, `apps/*/identity` | `Channel`, version chung, AUMID, scheme, `host-core::autostart` (Run key Windows, LaunchAgent mac, R2A-07), thử Keychain 3 trường hợp (cả test máy thật đổi chữ ký mục 4.3), icon; kiểm kê đường dẫn exe ghi ra file ngoài `ccm/` (mục 4.6 dòng 17) | `channel_never_changes_shared_identity`; thử tay Keychain; `external-paths-check.mjs` sau khi đổi thư mục cài | **Agent tự kiểm:** `cargo test -p host-core -j 4 channel autostart` xanh; `node scripts/external-paths-check.mjs --dry` chạy; bảng "ai ghi đường dẫn exe ra ngoài" đủ trong mục 4.6.<br>**Cổng kiểm (G3, chủ nhân):** Preview và bản chính cài song song, chung data; thử tay Keychain 3 trường hợp trên máy Mac thật; mọi chỗ trỏ `ccm/bin/*` hoặc tự ghi lại | WP-10.1, WP-05.3, WP-06.0 | M |
| 10.5 | P3 | win | Windows packaging (chủ WP; SPEC-05 mục 8 là phần Windows khớp theo) | `apps/win/Packager.toml`, `apps/win/nsis/hooks.nsh`, `scripts/dist-native.mjs` (nhánh win), `.github/workflows/desktop.yml` | 1. Kiểm cargo-packager hỗ trợ hook, tên uninstall key, cờ `/S --updated --force-run`. 2. 2 kênh. 3. Đổi tên file. 4. Không ký Authenticode (C17); ký gói update bằng khoá cargo-packager-updater của kênh; hướng dẫn SmartScreen trong README + release notes (mục 5.1). 5. Giữ `stageApk`. 6. Template NSIS cài WebView2 khi thiếu, shortcut có AUMID (SPEC-05 mục 8.1) | Test thuần script (như test `dist-tauri.mjs`); cài trên VM sạch; cài đè lên 4.2 (còn data, còn login); cờ im lặng; gỡ Preview không xoá `AppUserModelId\dev.ccm.monitor` của bản chính (R1B-21, SPEC-05 mục 4.2); VM Windows 10 sạch không WebView2 + ngắt mạng: cài xong, Monitor / Workspace native chạy, fallback hiện hướng dẫn, tray "Kiểm tra bản mới" chạy không cần webview (R1B-20) | **Agent tự kiểm:** test thuần `scripts/dist-native.mjs` (tên file, tham số, `jobs()`) xanh; `npm run dist:native -- --win --preview --dry` in đủ bước.<br>**Cổng kiểm (G3, chủ nhân trên VM):** installer 2 kênh chạy; 4.2 updater nhận được `Orrery-Setup-5.0.0.exe` giả; cài, gỡ, update Preview; autostart / protocol / AUMID đúng; 3 kịch bản VM ở cột test đạt | WP-10.4, WP-05.7, WP-05.8 | L |
| 10.6 | P3 | win | Windows updater | `apps/core/crates/host-core/src/update.rs`, `apps/core/crates/core-desk/src/update/*`, `apps/shell/src/update_host.rs` | Tích hợp cargo-packager-updater, 2 khoá, giữ `pre-update`, lớp sha256 | Feed local (`CCM_UPDATE_FEED` kiểu `allow_local`, `mod.rs:39`); chữ ký sai bị từ chối | **Agent tự kiểm:** `cargo test -p host-core -j 4 update` và `cargo test -p core-desk -j 4 update` xanh (chữ ký sai bị từ chối, feed local).<br>**Cổng kiểm (G3, chủ nhân):** cập nhật 5.0 preview.N lên N+1 xong, giữ data | WP-10.3, WP-10.5 | M |
| 10.7 | P3 | mac | macOS packaging (chủ WP; SPEC-06 mục 9 là phần mac khớp theo) | `apps/mac/*`, `scripts/dist-native.mjs` nhánh mac, `apps/mac/App/Orrery.entitlements`, `apps/mac/App/Mo-lan-dau.txt` | Archive 2 arch, ký ad-hoc (`codesign --sign -`), không notarize, không hardened runtime (C18), dmg theo SPEC-06 mục 9.2 kèm hướng dẫn mở lần đầu (chuột phải > Open, System Settings > Open Anyway, `xattr`); kiểm PTY, adb, `keyring`, mDNS, cổng LAN chạy | `codesign -dv` báo `Signature=adhoc`; tải dmg bằng Safari trên VM macOS 15 sạch, làm theo hướng dẫn mở được; Keychain hỏi lại sau update và Deny không mất secret (mục 4.3) | **Agent tự kiểm:** test thuần nhánh mac của `dist-native.mjs` xanh; `npm run dist:native -- --mac --preview --dry` in đủ 8 bước SPEC-06 mục 9.2.<br>**Cổng kiểm (G3, chủ nhân):** dmg 2 kênh mở được trên VM macOS 15 sạch theo hướng dẫn Gatekeeper; PTY, adb, keyring, mDNS, LAN chạy; test Keychain mục 4.3 đạt | WP-10.4, WP-06.0 | L |
| 10.8 | P3 | mac | macOS updater tự viết (port `update_host.rs`, C18) | `apps/mac/Sources/AppShell/Update/*`, `apps/core/crates/host-core/src/update.rs` (nhánh mac), `scripts/feed-entry.mjs` | Port `update_host.rs:52-69` (`hdiutil attach`, `ditto` sang `.ccm-new`, `xattr -dr com.apple.quarantine`, `hdiutil detach`, thay app, `open`) vào `host-core::update` + UI Swift; kiểm chữ ký Ed25519 (khoá kênh) + SHA-256; mục `darwin-*` trong `latest.json`; `minOs`; nút Settings; thử 4.2 `update_host` ditto sang 5.0 dmg. Không dùng Sparkle | `cargo test -p host-core -j 4 update` (chữ ký sai, sha lệch, chọn arch); test Node `feed-entry.mjs`; update Preview N lên N+1; 4.2 → 5.0 trên máy thật | **Agent tự kiểm:** `cargo test -p host-core -j 4 update` xanh; test `feed-entry.mjs` xanh; `xcodebuild test AppShellTests` xanh.<br>**Cổng kiểm (G3, chủ nhân):** update Preview N lên N+1 và 4.2 → 5.0 trên máy thật chạy; `xattr -l` bản mới không còn `com.apple.quarantine`; Keychain hỏi lại đúng hướng dẫn | WP-10.7 | M |
| 10.9 | P3 | win, mac | Preview lần đầu không có `prefs.json` | `apps/core/crates/host-core/src/prefs_boot.rs`, `webstorage.rs` (mở rộng cho EBWebView) | Windows đọc LevelDB `shell-webview`; spike macOS SQLite; màn chặn nếu thiếu | Fixture `Local Storage` thật (copy máy chủ nhân; chỉ giữ trên máy, test đọc đường dẫn ngoài repo (chủ nhân chốt C30)); E2E màn chặn mac (D4 của R1B, R2B-16): data dir có `ccm/` nhưng không `prefs.json`, Preview mac mở thì hiện màn "Cài Orrery 4.2, mở 1 lần" với link asset 4.2.N đúng arch, không ghi `prefs.json` rỗng | **Agent tự kiểm:** `cargo test -p host-core -j 4 prefs_boot webstorage` xanh với fixture.<br>**Cổng kiểm (G3):** Preview mở từ 4.1 trên Windows thấy đủ key; mac có kết luận ghi ở mục 4.4; E2E màn chặn mac xanh | WP-02.5, WP-10.4 | M |
| 10.10 | P3 | any | CI + feed + kiểm asset | `.github/workflows/{desktop,release,feed}.yml`, `scripts/release-assets-check.mjs` (mới) | Job build native (chỉ build, C16); `release` có `channel`; `feed.yml` ghi feed sau kiểm băm, `feed-*` luôn `prerelease: true`; yank; asset cầu 4.2.N trong release `v5.x`; `release-assets-check.mjs` chạy `pick_asset` của `v4.0.0`, `v4.1.0`, 4.2.N, HEAD trên danh sách asset trước publish | `actionlint`; test Node `release-assets-check.mjs` với danh sách asset giả; chạy thử trên nhánh; sau mỗi release `gh api .../releases/latest` trả `vX.Y.Z` | **Agent tự kiểm:** `actionlint` xanh; test `release-assets-check.mjs` xanh (không asset `Preview` nào khớp regex 4.x).<br>**Cổng kiểm (G3, chủ nhân):** tag `preview-v*` ra prerelease, tag `v*` ra `latest`; 4.0 / 4.1 chỉ chọn được asset cầu; sau G5 job Preview tắt (C13) | WP-10.5, WP-10.7 | M |
| 10.11 | P5 | win, mac | G5 handoff | `apps/core/crates/host-core/src/handoff.rs`, `.planning/RELEASE-5.0.0.md`, `.github/workflows/feed.yml` | Bản `preview.K+1` (Preview cuối, C13) hộp thoại chuyển, hook gỡ Preview (Win), gợi ý gỡ Preview + chuyển vào Thùng rác (mac), trỏ lại autostart / login item về bản chính (C28); tắt job Preview trong CI | `cargo test -p host-core -j 4 handoff`; cài 5.0.0 lên máy có Preview + 4.2; 3 tổ hợp | **Agent tự kiểm:** `cargo test -p host-core -j 4 handoff` xanh.<br>**Cổng kiểm (G5, chủ nhân trên VM):** 3 tổ hợp cài đạt: còn một bản, data nguyên | WP-10.5, WP-10.8, G5 | M |
| 10.12 | P12 | win, mac | Cắt Tauri | `apps/web-host/routes.json` (bước 1), `scripts/gen-desk-shim.mjs`, `apps/shell/e2e/*.cjs`, `scripts/qa-fast.mjs` (nhánh Tauri, bước 3), `apps/web/package.json` + test web của xterm / CodeMirror / shiki / lottie / three / habblaud (bước 4), `apps/shell/**` + `Cargo.toml` workspace (bước 5), `apps/shell/tauri.*.json`, `apps/shell/capabilities/*`, `Cargo.lock` (bước 6), `legacy.rs` (bước 7), `docs/env.md`, `CLAUDE.md` (bước 8) | Mục 6.2 bước 1 đến 8, mỗi bước một PR, sau mỗi bước chạy L0 đến L2; tag `pre-tauri-cut` trước bước 1. Bước 2 (gỡ `EmbedRoot`, embed mode, shim trang UI) do WP-07.14 làm | kiểm mục 6.3; `cargo tree -i tauri` trong `apps/core`, `apps/win`; `npm run typecheck`, `npm test` | **Agent tự kiểm:** sau mỗi bước `cargo test --locked -j 4` trong `apps/core`, `npm run typecheck`, `npm test` xanh; cuối cùng `cargo tree -i tauri` rỗng.<br>**Cổng kiểm (G12):** toàn bộ L0 đến L7 theo SPEC-09; bản native build và chạy trên 2 nền tảng; mục 6.3 đạt | WP-07.14, G11 | L |
| 10.13 | P1 | any | Tài liệu (mở lại mỗi mốc P1, P3, G5, P12) | các file ở bảng mục 8 | Theo bảng mục 8, đúng cột "khi nào" của mốc đang làm | `node scripts/index-check.mjs` | **Agent tự kiểm:** `node scripts/index-check.mjs` xanh; mọi dòng bảng mục 8 của mốc đang làm đã sửa.<br>**Cổng kiểm:** chủ nhân đọc lại tài liệu của mốc | không | S |
| 10.14 | P5 | any | Công cụ rollback | `scripts/feed-yank.mjs`, `ccm.native.forceWeb` UI, (tuỳ chủ nhân) cờ `rollback` trong feed | Yank, hướng dẫn rollback trong `docs/release-process.md`; test hạ cấp thật mục 7 | Chạy khô trên feed thử; VM 5.0 về 4.2.N, `data-snapshot` trước / sau | **Agent tự kiểm:** `node scripts/feed-yank.mjs --dry` trên feed thử in đúng thao tác.<br>**Cổng kiểm (G5, chủ nhân trên VM):** đẩy lùi được trong 1 lệnh; hạ cấp 5.0 về 4.2.N, `data-snapshot` trước / sau không lệch | WP-10.10, WP-07.7 | M |

Thứ tự: (SPEC-01 WP-01.V, 10.3) → (10.1, 10.2) = 4.2.0. 10.4 → (10.5, 10.7) → (10.6, 10.8) → 10.10 → Preview đầu (G3). 10.9 song song. 10.11 ở G5. 10.12 ở P12.

## 10. Rủi ro

| Rủi ro | Mức | Cách giảm |
|---|---|---|
| macOS 11 đến 14 bị ghi đè bằng app 15 (F6) | Cao | Mục 5.6: bắt buộc qua 4.2 bằng asset cầu (X11), 4.2 kiểm `minOs`; cổng ngày chờ Q3 |
| Đổi chữ ký mac làm vault tạo khoá mới, mất mọi secret (F9) | Cao | SPEC-01 WP-01.V muộn nhất trong 4.2.0, trước mọi bản đổi chữ ký; test máy thật mục 4.3 |
| Tauri 4.0 / 4.1 mở song song với native | Cao | Lớp tương thích mục 3.1; ma trận WP-10.1 |
| Không có cách ký Windows / macOS khi bắt đầu P3 (F3, F4) | Cao | Q1, Q2 trả lời trước P3; không ký thì SmartScreen / Gatekeeper cảnh báo, không có toast native |
| `semver.rs` bỏ hậu tố preview (F5) làm Preview kẹt | Cao | WP-10.3 trước mọi release preview; test bảng chân trị |
| Keychain hỏi quyền nhiều lần, hoặc từ chối làm mất secret trên máy | TB | Thử 3 trường hợp ở WP-10.4; hướng dẫn; ACL group nếu khả thi |
| cargo-packager NSIS khác Tauri ở khoá gỡ cài, hook, cờ | TB | WP-10.5 bước 1 kiểm trên VM; phương án template tuỳ chỉnh |
| 2 bản cùng cài, mở nhầm bản, mất pane khi "Thoát và mở" | TB | Hộp thoại nói rõ pane sẽ đóng; `quit` đi qua prompt lưu file |
| Origin localStorage đổi (cổng khác 4317) làm mất bản sao khi nhảy thẳng sang Preview | TB | Native giữ cổng 4317 cho fallback; `prefs.json` là nguồn thật |
| Keychain hỏi lại sau mỗi update mac vì ký ad-hoc (C18); chủ nhân bấm Deny | TB | Vault đã sửa (mục 4.3) nên không mất secret; hướng dẫn "Always Allow" trong release notes; test máy thật mục 4.3 |
| SmartScreen / Gatekeeper cảnh báo vì không ký (C17, C18) | TB | Hướng dẫn mục 5.1, 5.3; updater kiểm chữ ký Ed25519 + SHA-256 trước khi cài |
| Rate limit `api.github.com` cho updater 4.x | Thấp | Đã có hôm nay; feed mới dùng `releases/download` |
| Khoá ký updater lộ | Cao nếu xảy ra | 2 cặp khoá tách kênh; bản dự phòng offline; quy trình xoay khoá ở `docs/release-process.md` |
| Hạ cấp sau đổi schema 2 | TB | Mục 4.5: không đổi trước 90 ngày; backup `prefs.v1` |
| Updater cũ không có `digest` sha256 cho asset | Thấp | Kiểm ở WP-10.10 |

## 11. Câu hỏi mở

| # | Câu hỏi | Đề xuất mặc định |
|---|---|---|
| Q1 | Ký Windows bằng gì? | Đã chốt C17: không ký Authenticode, bỏ Azure Trusted Signing; hướng dẫn SmartScreen (mục 5.1); updater kiểm chữ ký cargo-packager-updater |
| Q2 | Có tài khoản Apple Developer chưa? | Đã chốt C18: không đăng ký; ký ad-hoc, không notarize, không Sparkle, giữ updater tự viết (mục 5.3); notification mac đo ở SPEC-06 WP-06.9 |
| Q3 | Số ngày 4.2.x là `latest` trước khi `v5.0.0` thành `latest` (bắt buộc qua 4.2 bằng asset cầu, X11) | Đã chốt C15: 45 ngày |
| Q4 | Sau G5, Preview còn được dùng để thử P6 đến P11 hay dừng? | Đã chốt C13: dừng Preview; P6 đến P11 phát thẳng bản chính (mục 5.7) |
| Q5 | Chấp nhận mất đăng nhập Browser pane trên mac khi dùng Preview (F8)? | Có, ghi release notes |
| Q6 | "Thoát và mở" có nên tự lưu pane sang `restoreMode` trước khi thoát? | Có, dùng luồng thoát hiện có |
| Q7 | Feed trên `github.com/.../releases/download/feed-*` hay Cloudflare Pages? | Đã chốt C19: GitHub Releases |
| Q8 | Chủ nhân muốn có kênh Preview cho Windows trước macOS? | Song song (V1-4), 2 nửa lệch max 1 phase (C34) |
| Q9 | Bundle id Preview mac `dev.ccm.monitor.preview` (R1A-12)? | Đã chốt C14: có; data dir vẫn chung |
| Q10 | Hạ cấp 5.0 về 4.2: tự động hay hướng dẫn? | Đã chốt C16: không tự động; hướng dẫn + bản 4.2.N luôn có trên Releases; không làm cờ `rollback` |
| Q11 | **[chờ chủ nhân]** (chưa có câu ở trang r3) Khi nào bỏ hỗ trợ nâng cấp trực tiếp từ 4.0 / 4.1 (gỡ asset cầu, bộ đọc LevelDB, lớp tương thích single instance)? | Sớm nhất 6 tháng sau 5.0.0 |
| Q12 | Gắn chéo kênh sau crash? | Đã chốt C23 + C10/C22: không giữ session nên không gắn chéo; khôi phục bằng `--resume` (mục 3.1) |
| Q13 | Buộc thoát có chủ ý coi như crash? | Đã chốt C10/C22: có, PTY đóng cùng app, mở lại khôi phục bằng `--resume` (mục 3.2) |
| Q14 | Bật autostart ở Preview thì mục chung trỏ sang Preview? | Đã chốt C28: có, Settings ghi rõ (mục 3.5) |
| Q15 | ~~`CCM_PTY_GRACE`~~ bao lâu? | Đã chốt C10/C22: không giữ session, bỏ `CCM_PTY_GRACE` |

## 12. Điểm lệch so với PLAN / SPEC khác

1. PLAN mục 3 viết "tới P4 mới thay bản chính" ở DECISIONS C12, "G5" ở PLAN và yêu cầu này: SPEC-10 theo G5 (Monitor P4 + Workspace P5).
2. PLAN và yêu cầu nói secret `ccm.http.env:*` sang keyring: không đúng dữ liệu (F2); SPEC-02 Q4 bỏ.
3. PLAN gọi "updater Tauri": thực tế updater tự viết (F1); SPEC-10 giữ máy trạng thái, thay phần tải + xác thực.
4. SPEC-09 dòng 311 hỏi cách cài khoá: khoá theo data dir, `ORRERY_E2E_NO_SINGLE` chỉ bỏ ctl, vẫn lấy `flock` trên data dir tạm (mục 3.3).
5. SPEC-02 C3 giả định "khoá single instance chung Preview + bản chính": SPEC-10 mục 3 hiện thực, thứ tự lấy khoá trước `Prefs::open`.
6. SPEC-02 mục H dòng 3 (v1 giữ nguyên tên key) là điều kiện của hạ cấp ở mục 4.5; không đổi schema trước 90 ngày.
7. SPEC-05 / 06 đã khớp ở vòng R1: `core-instance` + lớp tương thích (SPEC-05 mục 4.4, SPEC-06 mục 3.2), tên exe / `Packager.toml` / `ORRERY_CHANNEL` / `dist-native.mjs` (SPEC-05 mục 8), 1 mục autostart chung kênh (SPEC-05 mục 4.6, SPEC-06 mục 5.5 chọn LaunchAgent), feed GitHub Releases `feed-*` (SPEC-05 mục 8.3, SPEC-06 mục 1.3, 9.4), 2 dmg theo arch, id debug `dev.ccm.orrery.shell`.
8. Vòng R2: `instance.json` chỉ app ghi; chốt C10/C22 bỏ `pty-session.json` (không giữ session PTY). Đóng gói Win / mac chỉ có 1 chủ WP ở spec này (WP-10.5, 10.6, 10.7, 10.8); SPEC-05 / 06 trỏ về. Sửa vault: chủ WP là SPEC-01 WP-01.V.

## Lịch sử sửa

| Vòng | Ngày | Đã áp |
|---|---|---|
| R1 | 09/12/2026 | X1 (mục 3.1 `instance.json` mục `pty`, 3.2), X10 (mục 3.1 lớp tương thích Win + mac, 3.2, WP-10.1 ma trận, mục 6.1), X11 (mục 4.4, 5.5, 5.6 asset cầu, 6.1, WP-10.3, 10.10, Q3, Q11), X12 (F9, mục 2.3, 4.3, WP-10.0), X15 (mục 4.1 bước 8 đến 10), X22 (mục 4.1), X26; R1A-11, R1A-12 (Q9), R1A-21 (mục 7), R1A-32 (mục 3.4), R1A-35 (mục 5.4); R1B-01, R1B-03, R1B-05, R1B-09, R1B-11, R1B-12 (F10, tên asset `_`), R1B-13 (mục 7, Q10), R1B-20 (WP-10.5), R1B-21 (mục 4.6 hàng 12 đến 15), R1B-24 (mục 5.2, 5.7), R1B-25 (mục 5.6), R1B-30 (mục 1) |
| R2 | 09/12/2026 | Y2 (mục 3.1 tách `instance.json` của `core-instance` và `pty-session.json` của `orrery-core`, thứ tự khởi động, kiểm `proto`, gắn chéo kênh theo câu `crossAttach`; mục 3.2, 3.3 E2E vẫn ghi `pty-session.json`; WP-10.1), Y11 (mục 3.1 siết socket `/tmp` mac + lọc đối số chung Win / mac trong `core-instance::compat`; mục 3.5 LaunchAgent qua `host-core::autostart`; WP-10.0 thành tham chiếu SPEC-01 WP-01.V; WP-10.5, 10.7 nhận phần đóng gói từ SPEC-05 / 06), Y12 (mục 4.1 bước 8: `rev` theo key, panic hook `try_lock` 200 ms), Y16 (mục 4.6 dòng 16 profile WebView2 chung, 17 đường dẫn exe trong config Codex / DeepSeek / Claude, 18 sessionStorage; mục 3.2 hộp thoại "Thoát và mở"; WP-10.4 `external-paths-check.mjs`); R2A-03, R2A-07 (vị trí `core-instance`, autostart sang `host-core`), R2A-11, R2A-22; R2B-05, R2B-12, R2B-13 (ma trận G3 không có 5.0, 5.0 từ G5), R2B-16 (E2E màn chặn mac ở WP-10.9), R2B-20. Câu [chờ chủ nhân] trỏ id r3 (`bundle`, `upgrade`, `downgrade`, `winsign`, `apple`, `previewAfter`, `feed`, `vault`, `fixtures`, `crossAttach`, `forceQuit`, `loginItem`, `grace`); Q10 đổi đề xuất theo mặc định r3 |
| R3 | 09/12/2026 | Z2 (mọi WP tách xong khi Agent tự kiểm / Cổng kiểm, ghi người chạy cổng; câu `agentBuild`), Z4 (bảng WP đủ cột chuẩn; WP-10.13 phase P1, mở lại mỗi mốc; thang cỡ theo ngày như SPEC-05 / 06), Z9 (10.12 liệt kê file chạm theo mục 6.2, bước 2 thuộc WP-07.14), R3-08 (ô phụ thuộc chỉ còn id WP: 10.4, 10.7, 10.12, 10.13, 10.14) |
| Áp trả lời R3, 09/12/2026 | 09/12/2026 | ANSWERS-R3 C3 + C9 (mục 5.1 WebView2, 6.1, 6.2: bỏ `widgets.html`, chỉ Browser pane là webview), C13 (mục 0, bảng 1, 5.4, 5.7 viết lại: sau G5 dừng Preview, P6 đến P11 phát thẳng bản chính, gỡ Preview + trỏ lại login item; mục 6, 7 `forceWeb` chỉ build debug; WP-10.10, WP-10.11; Q4), C14 (bảng 2.1, Q9), C15 (bảng 1, mục 5.6: 45 ngày; Q3), C16 (mục 7 không tự hạ cấp; Q10), C17 (F3, mục 5.1 không ký Authenticode, bỏ Azure Trusted Signing, hướng dẫn SmartScreen, updater vẫn kiểm chữ ký cargo-packager-updater; WP-10.5; rủi ro; Q1), C18 (mục 0, F4, F9, 2.2, 2.3, 4.3, 5.3 viết lại: ký ad-hoc, không notarize, bỏ Sparkle 2, updater tự viết port `update_host.rs` với `ditto` + xoá quarantine, Keychain hỏi lại sau mỗi update + test + hướng dẫn, Gatekeeper lần đầu chuột phải / System Settings; 5.4 bỏ appcast; 5.6; mục 8; WP-10.7, WP-10.8 đổi thành updater tự viết; rủi ro; Q2), C19 (Q7), C21 (mục 4.3 vault phát hành trong 4.1.x kế tiếp, commit `41545980`), C23 (mục 3.1 không gắn chéo kênh, `cross_channel_never_attaches`; Q12), C28 (mục 3.5, 5.7; Q14), C30 (WP-10.9 fixture chỉ giữ trên máy), C31 (mục 9 agent tự build debug / QA + E2E nhóm WP), C34 (mục 9 hai nửa lệch max 1 phase; Q8); C6 (mục 8 `core-principle.md` có ngoại lệ #10); C10 / C22 mâu thuẫn: giữ phần giữ session, nhãn `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]` (mục 3.2, Q13, Q15) |
| Chốt C10/C22, 09/12/2026: không giữ terminal khi crash lẫn buộc thoát, bỏ chế độ giữ session (`reviews/ANSWERS-R3.md` mục "Chốt C10 / C22", chi tiết `reviews/C10-C22-applied.md") | 09/12/2026 | Bảng 3.1 bỏ dòng `pty-session.json`, thứ tự khởi động viết lại, khoá nhả, bảng 3.2 (khoá process chết, buộc thoát), mục 3.3 E2E, WP-10.1 bước 6 + test, Q12, Q13, Q15, ghi chú 8 |
