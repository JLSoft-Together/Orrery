# WIN-SKELETON: khung sớm app Windows GPUI (`apps/win`)

Ngày 15/12/2026. Mục tiêu: chủ nhân xem sớm UI native Windows theo wireframe Orca (`.planning/native-ui/wireframe-orca/index.html`). Dev, test, chụp trên mac (backend GPUI macOS); phần chỉ có ở Windows để sau. Không đụng `apps/core/crates/host-core`, `apps/shell`, `apps/android`, `apps/mac`, `apps/core/Cargo.toml` / `Cargo.lock`.

## Đã làm

- Crate `apps/win` (package `orrery-win`, lib + bin), workspace Cargo riêng, `Cargo.lock` riêng, `rust-toolchain.toml` = 1.100.1, `deny.toml` chép từ `spikes/native/s0-pin`, `rustfmt.toml` (max_width 180). Cặp pin đúng `GPUI_PIN.md`: `gpui-kit =0.13.0` + `gpui = { package = "gpui-pre", version = "=0.3.16" }`. `apps/win/target/` vào `.gitignore`.
- Cây module theo SPEC-05 §1.2 (chỉ phần cần bây giờ): `boot/`, `window/`, `app/`, `ui/{tokens,theme,fonts,i18n,icons}.rs` + `ui/kit/`, `vm/`, `term/`, `features/{rail,workspace,palette,statusbar}`. Mọi file ≤ 400 dòng (lớn nhất 255).
- Bộ kit (design system) theo yêu cầu chủ nhân giữa chừng: token `Space` / `Radius` / `Size` / `Type` + `Tone` + `Elevation` (3 mức O5), widget `button` (4 kiểu), `icon_button`, `chip`, `kbd`, `segmented`, `status_icon` / `status_badge` / `status_label`, `attention_badge`, `tag`, `meter`, `list_row`, `panel`, `sidebar`, `tab_strip` / `tab` (pill), `pane_header`, `split_divider`, `popover` / `menu_item` / `menu_section`, `tip`, `text_field`, `empty_state`, `shimmer`. Tên khớp SPEC-04 §5 và kit mac (`Tone` Primary / Secondary / Tertiary, `Radius` TAG 6 / CONTROL 8 / CARD 12 / DIALOG 18, row 32). Feature chỉ ghép kit + token; `apps/win/tests/arch.rs` chặn số đo / màu / font thô, literal UI, import chéo feature, comment, file > 400 dòng. Bảng API ở `.code_index/win.md`.
- Theme: 3 theme `orrery-light`, `orrery-dark`, `galaxy` resolve từ `ui-base` (path dep chỉ đọc, token `packages/mist-tokens/dist/themes.json`), palette terminal từ `TermPalette::for_theme`. Galaxy: canvas / rail / surface / well = `#000000`, không sao, không trang trí (quyết định chủ nhân); test contrast ink / ink-faint / màu trạng thái ≥ 4.5 trên mọi nền của cả 3 theme. Đổi theme: palette, `Ctrl+Shift+L`, bấm tên theme ở statusbar. Không gradient, không blur.
- Font bundle: `CascadiaMono-Terminal.ttf` + 2 Noto Symbols subset (lấy từ `apps/mobile/assets/fonts`, kèm `LICENSES.txt`) nạp bằng `add_fonts`; chữ UI dùng font hệ thống (`.SystemUIFont` mac, `Segoe UI` Windows).
- i18n: Catalog của `ui-base` + `apps/win/i18n/{en,vi}.json` (64 khoá, test cùng bộ khoá, đổi ngôn ngữ trong palette hoặc `ORRERY_LOCALE` / `LANG`).
- Dữ liệu: trait `SessionSource`; `DevCoreSource` (thread riêng, `tungstenite` sync, `ws://<addr>/ws` + header Origin, nhận `{seq, events}`, backoff 1, 2, 4, 8, max 10s); `FixtureSource` (6 session y wireframe, 2 subagent, activity, 2 màn ANSI). DTO serde tối thiểu theo `packages/shared/src/types.ts` (event lạ bỏ qua, status lạ = Unknown, patch `null` = xoá trường). Không dùng type Rust của core (không có crate DTO monitor độc lập, kéo `core-store` thì nặng).
- `VmModel` (Entity): gom mọi message có sẵn thành 1 lần cập nhật + 1 notify; cache snapshot `snapshot-v1.json` ở cache dir (`ORRERY_WIN_CACHE_DIR` để test) đọc nền lúc mở, hiện "Bản lưu, đang kết nối" tới khi có snapshot thật.
- Màn: rail (Tìm + Ctrl+K, Cần bạn + badge, Tasks, PROJECTS, cây máy > project > nhánh > session > subagent đang chạy, fold, uniform_list ảo hoá, shimmer tĩnh khi chưa có dữ liệu, empty state), workspace (card chung, nhóm pane cạnh nhau seam 1px, nhóm đầu 1.45, tab pill có icon trạng thái + đóng + nút +, pane header crumb / trạng thái icon + chữ / Terminal | Chat / Ctrl+.), terminal (shell local qua `portable-pty`, model `term_core::TermModel`, renderer theo spike s1: cache dòng theo hash, shape ngoài khoá, IME qua `EntityInputHandler`), chat view (bubble người dùng, tool gập 1 dòng, ghi chú subagent, badge trạng thái, card Cần bạn, composer tắt nút gửi), palette (lệnh + session, lọc prefix / substring / subsequence, ↑ ↓ Enter Esc), statusbar (quota Claude / Codex, RAM, số terminal, số shell, kết nối icon + chữ, theme). Tiêu đề cửa sổ đổi theo pane đang focus.
- Phím: `Ctrl+K` palette (không bind trong Terminal để shell giữ kill-line; dùng `Ctrl+Shift+K` / `Cmd+K`), `Ctrl+.` đổi terminal / chat, `Ctrl+Shift+T` shell mới, `Ctrl+Shift+D` chia phải, `Ctrl+Shift+W` đóng tab, `Ctrl+Shift+L` đổi theme; mac thêm `Cmd+…`.

## Test và đo

- `cargo test -j 4`: **49 pass, 1 ignore** (lib 45 gồm 2 `#[gpui::test]` cho `VmModel`, `tests/arch.rs` 4; test ignore `tests/dev_core_live.rs` đã chạy tay với core dev + demo fixture: 5 terminal, 27 agent, 5 project). PTY thật có test `shell_echoes_input` (unix).
- `cargo clippy -j 4 --all-targets` và `--features qa-shot`: 0 cảnh báo. Chỉ build debug.
- Idle khi nối core dev có demo fixture tick 1,5 s: CPU 0,04 s trong 10 s (~0,4%), RSS 105 MB (debug). Cửa sổ mở ngay, dữ liệu đến sau (nguồn chạy nền, cache đọc nền).
- QA: `orrery-core serve --dev` (bản release có sẵn, `CCM_PORT=4517`, `CCM_DATA_DIR` tạm, demo fixture riêng; không đụng app thật đang ở 4317). 3 ảnh cuối (ngoài repo): `win-light-fixture-vi.png` (light, tiếng Việt, 2 nhóm pane + shell), `win-dark-chat.png` (orrery-dark, chat view), `win-galaxy-live.png` (galaxy, dữ liệu live, 2 pane). Đã dừng mọi process đã mở, xoá file tạm.

## Ghi chú cho agent

- Phiên này hết quota xem ảnh nên so ảnh bằng OCR (Vision của macOS, script swift tạm) + đo pixel: rail đủ cây, header / tab / statusbar đủ chữ, khung hộp ANSI đúng, galaxy nền `(0,0,0)`. Agent sau nên mở 3 ảnh xem bằng mắt một lượt.
- Chụp không cần quyền ghi màn hình: build `--features qa-shot` (bật `test-support` của GPUI để có `Window::render_to_image`), env `ORRERY_WIN_SHOT=<png>` chụp sau `ORRERY_WIN_SHOT_DELAY_MS` rồi thoát. `cargo test` có integration test sẽ build lại binary không có feature: build lại `--features qa-shot` trước khi chụp.
- `orrery-core serve` thoát khi stdin đóng: chạy kiểu `sleep N | orrery-core serve --dev`.
- `Task` lưu trong struct mà tự gán `None` trong chính nó sẽ huỷ chính nó: save cache dùng cờ `save_pending` + `detach`.
- Chuỗi i18n có `@` phải viết `{'@'}`, nếu không Catalog lỗi "linked message".
- Theme `orrery-light` theo token có well terminal tối (`#1a1a1c`), khác wireframe (terminal sáng): giữ token, cần chủ nhân chốt nếu muốn đổi.

## Khác wireframe (còn thiếu)

- Titlebar: dùng titlebar hệ thống (C9), không có hàng giả có `Ctrl+K lệnh` / `Ctrl+J nhảy`; `Ctrl+J` chưa có.
- Inbox Cần bạn (màn 3) và hộp chọn máy (màn 4) chưa làm; bấm Cần bạn nhảy tới session chờ đầu tiên. Máy chỉ có "Local".
- Session từ core dev chưa có terminal thật (chưa attach PTY của pane): hiện empty state, chat view lấy từ activity (tool + tên file khi core gửi `title`). Nút trong card Cần bạn và composer chưa nối (ngoại lệ 6, pane-input).
- Kéo seam đổi cỡ nhóm, kéo tab, chọn text / copy trong terminal, link, tìm, menu chuột phải: chưa có. Palette nhận phím trực tiếp, chưa có IME trong ô tìm.
- Tuổi session (2m, 9m) chỉ tính lại khi có event mới.
- Font UI chưa bundle (Inter / Be Vietnam Pro TTF chờ pipeline WP-04.4), weight variable font chưa kiểm.
- Settings / Help / Tasks chỉ là dòng tĩnh.

## Kiểm trên Windows (chưa chạy)

- Build + chạy `x86_64-pc-windows-msvc`, `cargo deny check licenses` với lock mới (thêm `portable-pty`, `tungstenite`, `image` qua `qa-shot`).
- ConPTY: `CommandBuilder::new_default_prog` ra shell gì (cmd / pwsh), trả lời query (`Platform::answers_queries` = Windows, view gọi `answer_queries` sau mỗi lần wake), resize, đóng tab có kill cây process.
- Font `Segoe UI` / `Cascadia Mono` trên DirectWrite, fallback Noto Symbols, chữ Việt xếp dấu.
- Titlebar: `titlebar: Some(..)` (None trên Windows là ẩn titlebar), màu titlebar theo theme (`DWMWA_USE_IMMERSIVE_DARK_MODE`, SPEC-05 §3.1), icon + version resource (`build.rs` chưa có).
- IME tiếng Việt / CJK trong terminal (spike S3), phím `Ctrl+.` qua bàn phím các layout, `Ctrl+K` không bị terminal nuốt sai.
- Đo idle CPU và frame khi resize trên Windows (vsync DWM), DPI theo màn hình.
- Tray, toast, single instance, deep link: chưa làm (ngoài phạm vi lượt này).

## Để chuyển sang host-core / FFI

- Thay `vm/dev_core.rs` bằng nguồn cài từ `host-core` (SPEC-05 §1.3, §5.3): `HostCore::prepare` trước GPUI, `core.attach(WinUi, ShellKind::Native(WinEffects))` trong `run`; pump monitor ở `host-core` xuất `Frame` qua `FrameSink` -> `VmSink(async_channel::Sender<Frame>)`. `VmModel::start` đã có đúng mẫu (channel + gom batch), chỉ đổi kiểu message từ `SourceMsg` sang `Frame` và đọc `Arc<VmSnapshot>` thay vì `MonitorState`.
- `vm/dto.rs`, `vm/state.rs`, `vm/tree.rs` thay bằng `core-vm` khi crate có (reducer + view dẫn xuất rail); `vm/status.rs` giữ phần icon / màu (UI), bỏ phần parse.
- Terminal: thay `term/session.rs` (portable-pty tự mở) bằng `TermHub` trên host-rt (SPEC-03 §3); `term/view.rs` + `paint.rs` giữ nguyên, chỉ đổi chỗ lấy model và chỗ ghi input. Session của core lúc đó có PTY thật, empty state "chưa gắn terminal" bỏ đi.
- Composer / nút Cần bạn: gọi action workspace của `host-core` (pane-input) khi P5 bật.
- Phím: chuyển `app/keymap.rs` sang registry `core_vm::shortcuts` (SPEC-05 §5.2).

## Round 2 (15/12/2026)

Mục tiêu: làm tiếp `apps/win` theo wireframe Orca, khớp tên / hành vi với kit mac (`mac.md`), không đụng `apps/core`, `apps/shell`, `apps/mac`, `apps/android`.

### Đã làm

- **Terminal theo theme**: `ui/term_palette.rs::for_theme`. `orrery-light` có terminal sáng như wireframe (nền `#fbfbfc`, chữ `#1c1e22`, ANSI tối giống `Themes.ansiLight` của mac, vùng chọn `#cdd9f0`); `orrery-dark` lấy từ token; galaxy đen `#000`. Màu match / match đang chọn của tìm kiếm có riêng mỗi theme. Test: chữ và ANSI 1 đến 14 đạt contrast ≥ 4.5 trên nền sáng.
- **Inbox "Cần bạn"** (`features/inbox`): gom session chờ từ mọi máy, mỗi session 1 nhóm (máy, project / nhánh, role), card theo loại: xin quyền, câu hỏi, đang chờ, lỗi, xong có thay đổi (`GitDiffStat` mới trong DTO, đúng `types.ts`). Header có chip "N chờ" + lọc theo máy. Nút trả lời gọi trait `PaneInput` (`vm/pane_input.rs`) **chỉ khi chủ nhân bấm** (ngoại lệ 6); `DevPaneInput` (fixture / `--peers`) ghi lại + log, `UnavailablePaneInput` (core dev) báo "Chưa nối pane-input". Câu đã gửi thì khoá nút; role view chỉ xem. Nút Mở pane / Xem diff / Bỏ qua. Mở qua rail, `Ctrl+Shift+I` (mac `Cmd+I`), palette.
- **Session mới** (`features/launch`): hộp thoại theo wireframe màn 4: chọn máy (Local, mac-mini role full, win-pc offline bị mờ), project của máy đó, agent Claude / Codex / Shell; Enter tạo, Esc huỷ. Local: mở tab terminal chạy `claude` / `codex` (login shell, giữ shell sau khi thoát; Windows `cmd.exe /K`) hoặc shell ở thư mục project. Máy ghép: chặn kèm lý do (offline / thiếu role full / "có ở SPEC-11"), giống `LaunchBlock` mac. `Ctrl+Shift+N` (mac `Cmd+N`).
- **Máy ghép trong rail** (fixture): cây máy > project > nhánh > session; mỗi máy có dot online / offline (tooltip), tag role; máy offline gập sẵn. Crumb pane hiện tên máy. Statusbar thêm "N máy" khi có máy ghép.
- **`Ctrl+J`**: palette nhảy (session + worktree mọi máy), tách khỏi `Ctrl+K`; `Ctrl+J` không bind trong terminal (shell giữ LF), trong terminal dùng `Ctrl+Shift+J`.
- **IME trong ô tìm**: kit `TextInput` (entity, `EntityInputHandler`, chữ đang gõ gạch chân, caret trái / phải / Home / End, dán); logic thuần `ui/text_edit.rs`. Palette và thanh tìm của terminal dùng chung.
- **Tương tác**: kéo tab đổi thứ tự / sang nhóm khác (ghost pill, viền focus khi thả); kéo seam đổi cỡ nhóm (vùng bắt 8 px, mỗi nhóm min 12%, đúp click chia đều); chọn chữ trong terminal (1 / 2 / 3 click: ký tự / từ / dòng, alacritty `Selection`), copy `Ctrl+Shift+C` (nối link bị ngắt dòng qua `term_core::copy::selection_text`), dán `Ctrl+Shift+V` (bracketed paste); link: giữ Ctrl (mac Cmd) rê chuột thì gạch chân URL, Ctrl + click mở trình duyệt hệ thống (`term_core::links::link_at`, chỉ http/https); tìm `Ctrl+Shift+F`: tô match + match đang chọn, Enter / Shift+Enter, cuộn tới dòng, đếm "2 / 5".
- **Tuổi session**: 1 timer chung trong `VmModel` (1 s khi có session < 60 s, còn lại 30 s), dựng lại cây và chỉ notify khi nhãn đổi; không timer theo dòng.
- **Font UI**: SPEC-04 §2 chốt font UI mặc định là font hệ thống (không bundle); app đặt `Segoe UI Variable Text` + fallback `Segoe UI` (mac `.SystemUIFont`) ở gốc. 9 họ UI tuỳ chọn (Inter, Be Vietnam Pro...) vẫn chờ pipeline TTF WP-04.4.
- i18n en + vi cho mọi chuỗi mới; test arch mới: khoá i18n dùng trong code phải có ở cả 2 file.

### Test

- `cargo test -j 4`: **82 pass, 1 ignore** (lib 72, `tests/arch.rs` 5, `tests/ui_flows.rs` 5 `#[gpui::test]`: Inbox chỉ gửi khi bấm và chỉ 1 lần, `Ctrl+J` mở session máy ghép, IME + gõ vào palette, session mới tạo shell local, copy + tìm trong terminal).
- `cargo clippy -j 4 --all-targets` và `--features qa-shot`: 0 cảnh báo. `cargo fmt` sạch. Chỉ build debug.

### QA (ảnh ngoài repo, `/private/tmp/claude-501/s/735000351143/scratchpad/win-r2/`)

`light-terminal-vi.png`, `inbox-light-vi.png`, `inbox-galaxy-en.png`, `new-session-galaxy-vi.png`, `jump-dark-en.png`, `find-light-en.png`, `live-peers-dark-en.png` (core dev thật port 4517, `CCM_DATA_DIR` tạm, demo fixture 4 session + máy ghép fixture). Kiểm bằng OCR (Vision) + lấy mẫu pixel vì phiên hết quota xem ảnh: nền terminal light `#fbfbfc`, galaxy `#000000`, Inbox đủ 4 card + nút + lọc máy, hộp session mới đủ máy / project / agent / footer, palette nhảy lọc "crop" ra worktree + session mac-mini, tìm "rail" có pixel màu match và match đang chọn. Đã dừng core, demo fixture, app; port 4517 trống.

### Còn thiếu

- `PaneInput` thật (host-core P5); Inbox chưa có ô "Nhập số khác" / gõ chữ trả lời; card trong chat view chưa có nút trả lời.
- Máy ghép chỉ là fixture (SPEC-11 chưa có nguồn thật); tạo session trên máy ghép bị chặn.
- Session mới chưa có worktree (Tạo mới / Có sẵn / Gốc) và model như wireframe; agent chọn lần trước chỉ nhớ trong phiên.
- Chọn chữ chưa tự cuộn khi kéo quá mép, chưa có chọn khối (Alt), chưa gửi mouse report cho app dùng chuột; link file (`path:line`) chưa mở.
- Kéo tab chưa tạo nhóm mới khi thả ra mép; cỡ nhóm chưa lưu qua lần mở sau.
- Rail: tên session ở độ sâu 3 bị cắt sớm khi có tag model + tuổi (giống wireframe nhưng hẹp hơn); cần chủ nhân chốt có ẩn tag model khi hẹp không.
- `node scripts/index-check.mjs` báo 2 lỗi cũ ở `lookup.md` (`apps/shell/src/links.rs`, `tray_waiting.rs` đã bị xoá bởi việc khác), không thuộc `apps/win`.

### Kiểm trên Windows (thêm cho Round 2)

- `claude` / `codex` qua `cmd.exe /K` trong ConPTY (PATH có `claude.cmd`?), có nên dùng `pwsh -NoExit -Command` thay `cmd`.
- `Segoe UI Variable Text` có trên Windows 11; Windows 10 phải rơi về `Segoe UI`.
- IME tiếng Việt / CJK trong `TextInput` (palette, thanh tìm) qua TSF, vị trí khung gợi ý (`bounds_for_range` trả cả ô).
- `Ctrl+Shift+C/V/F`, `Ctrl+J` không đụng phím tắt của IME / hệ thống; `cx.open_url` mở trình duyệt mặc định.
- Kéo tab / seam với DPI khác nhau, con trỏ `col-resize`.

## Round 3 (15/12/2026)

Mục tiêu: khớp round 3 của app mac (`mac.md`), phần cần core thật đứng sau trait có stub, chạy được với nguồn dev. Không đụng `apps/core`, `apps/shell`, `apps/mac`, `apps/android`.

### Đã làm

- **Session mới**: thêm WORKTREE (Tạo mới / Có sẵn / Gốc, mặc định Gốc) và MODEL (Claude: mặc định CLI, opus, sonnet, haiku; Codex: mặc định, gpt-5-codex, gpt-5; giống `LaunchAgent.models` mac), `Alt+M` (mac `Opt+M`) xoay model. Có sẵn: chọn worktree phụ của project từ `WorktreeIndex`. Tạo mới: ô tên nhánh (IME), chạy `claude --worktree <nhánh>` để Claude tự tạo worktree (không có lệnh git ghi nào trong app); Codex / Shell bị chặn kèm lý do; tên nhánh sai ký tự bị chặn. Lệnh chỉ gồm token an toàn (`is_safe`). Agent lần trước + model theo agent lưu ở `prefs-v1.json` (lưu cả khi bấm Hủy, như mac).
- **Done card**: "Xem diff" mở tab Changes (`ToolTab::Changes`) ở cwd session; "Review bằng Codex" mở tab `codex review --uncommitted` ở cwd, chỉ khi chủ nhân bấm (ngoại lệ 9), chỉ session local (máy ghép tắt nút).
- **Changes view** (`features/changes`): danh sách file (chữ M/A/D/R/U/!/T có màu) + diff ảo hoá (`uniform_list`, gutter cũ / mới, nền cộng / trừ), nút tải lại. `GitSource` trait (`vm/git.rs`), `ProcessGitSource` chạy `git -C <cwd>` chỉ đọc (`status --porcelain=v1 -z`, `diff HEAD -M`, file mới `diff --no-index /dev/null`, `worktree list --porcelain`), `GIT_OPTIONAL_LOCKS=0`, timeout 10s rồi kill, luôn ở `background_spawn`. Fixture dùng `SampleGitSource`.
- **Worktree**: `WorktreeIndex` (hỏi mỗi cwd 1 lần, cache trong bộ nhớ, refresh khi cửa sổ được focus, max 1 lần / 5s). Cây rail gộp session ở worktree phụ về project chính, nhánh lấy từ `git worktree list`.
- **Files pane** (`features/files`): cây lười (mở thư mục mới `list`, nền), viewer chỉ đọc ảo hoá, file > 2 MB / nhị phân báo thay vì đọc, tìm trong file (`Ctrl+F` / `Cmd+F`, Enter / Shift+Enter, đếm "3 / 20", tô match + match đang chọn, cuộn tới dòng), mở từ palette ("Files của project này", `Ctrl+Shift+E`).
- **Settings window** (cửa sổ riêng, `Ctrl+,` / `Cmd+,`, dòng Settings ở chân rail): theme, ngôn ngữ en / vi, cỡ chữ terminal 10 đến 22 (mặc định 13 như mac, đo lại ô và xoá cache dòng), agent mặc định, bật / tắt thông báo. Lưu `prefs-v1.json` (config dir, `ORRERY_WIN_PREFS_DIR`), ghi nền sau 400 ms. Theme / ngôn ngữ đổi từ palette, statusbar cũng được lưu.
- **Rail**: `Space::TREE_INDENT` 10 px (trước 14), lề trái 4 px, gap trong dòng cây 6 px; chevron nằm trong `fold_slot` cùng cỡ icon, vùng bấm vẫn cả dòng 32 px. Tag model chỉ hiện khi tên + tag vừa chỗ (đo bằng text system), nếu không thì ẩn tag trước, tuổi luôn giữ (`rows.rs::show_model`, test).
- **Tab / nhóm**: khi đang kéo tab hiện 2 vùng thả ở mép trái / phải, thả vào tạo nhóm mới (max 4, tab cuối của nhóm không tách được); cỡ nhóm lưu `group_weights` sau khi kéo seam / đúp click, áp lại khi số nhóm khớp (kể cả lần mở sau). Link file `path:line` trong terminal (Ctrl / Cmd + click) mở tab Files ở cwd terminal, mở cây tới file, cuộn và tô dòng.
- **Thông báo (O13)**: `NotifyTracker` (báo khi đổi sang chờ / lỗi / xong có thay đổi, bỏ lần đầu), `NotifyPolicy` max 3 / project / 60s, bị giữ thì lần sau thêm "+N thông báo khác"; id theo session (thay thế), thread theo project; chỉ gửi khi cửa sổ không active và prefs bật. Trait `Notifier`: `LogNotifier` (stub dev, in log), Windows toast để sau.
- Kit mới: `code_line` + `LineTone`, `drop_edge`, `text_width` / `tag_width`, icon `diff`, `minus`. i18n en + vi: 54 khoá mới.

### Test

- `cargo test -j 4`: **111 pass, 1 ignore** (lib 95, `arch` 5, `ui_flows` 5, `ui_round3` 6: nhớ agent / model qua lần mở, done card mở Changes + Review chỉ local, link file mở Files đúng dòng + tìm, Settings lưu theme / font / ngôn ngữ, cỡ nhóm áp lại, thông báo gom + giới hạn + tắt theo prefs). Unit: parse status / worktree / diff, `WorktreeIndex`, tree gộp worktree, prefs round-trip, policy, `show_model`, `indent`, layout thả mép, `resolve_link`, git thật đọc repo này.
- `cargo clippy -j 4 --all-targets` và `--features qa-shot`: 0 cảnh báo. `cargo fmt --check` sạch. Chỉ build debug.

### QA (ảnh ngoài repo, `/private/tmp/claude-501/s/735000351143/scratchpad/win-r3/`)

Tốt nhất: `new-session-light-vi.png` (worktree + model), `changes-galaxy-en.png` (diff mẫu), `files-dark-vi.png` (cây mở tới `src/rail/fold.rs`, dòng 48 tô), `live-changes-dark-en.png` (core dev thật port 4517 + demo fixture, Changes đọc `git status` thật của repo này). Thêm `settings-light-en.png`, `inbox-galaxy-vi.png` (card xong có "Xem diff" + "Review bằng Codex"). Kiểm bằng OCR Vision + histogram màu (phiên hết quota xem ảnh): đủ chữ, text viewer có màu ink, dòng đích có nền `fill_strong`. Đã dừng core + demo fixture (theo PID), port 4517 trống, xoá prefs / cache / data tạm.

### Còn thiếu

- Tạo worktree cho Codex / Shell cần host (PTY host tạo `<repo>-wt/<branch>`, `claude-code-integration.md` §438); app không tự chạy git ghi.
- `Notifier` thật: toast Windows (WinRT) và nhấn thông báo để mở session chưa có; mac chỉ stub log.
- Changes chưa tự tải lại khi file đổi (nút tải lại + mở lại tab); chưa ghi chú theo dòng (O10). Files chưa có tô cú pháp, chưa theo dõi file đổi.
- Vùng thả mép chỉ hiện khi đang kéo (`has_active_drag`), chưa chụp được bằng QA offscreen.
- Settings chưa có mục font UI (chờ WP-04.4), Help vẫn là dòng tĩnh.
- `index-check` còn 16 lỗi cũ (file `apps/shell/src/disk_*.rs` và report WP-01.7 do việc khác), không thuộc `apps/win`.

### Kiểm trên Windows (thêm cho Round 3)

- `git` trong PATH, `CREATE_NO_WINDOW` không bật console; `diff --no-index -- /dev/null <file>` trên Git for Windows; đường dẫn `\` trong `WorktreeTable::lookup` và `resolve_link` (test `resolve_link` chỉ chạy unix).
- `claude --worktree` qua `cmd.exe /K` (tách token), `codex review --uncommitted` trong ConPTY.
- Cửa sổ Settings thứ 2 (owner, vị trí, DPI), `Ctrl+,` không bị IME nuốt; prefs ở `%APPDATA%\orrery-win\prefs-v1.json`.
- Đo chữ (`text_width`) bằng DirectWrite cho tag model; thả tab ở mép với DPI khác nhau.

## Round 4 (15/12/2026)

Mục tiêu: khớp round 4 của app mac, cộng 3 yêu cầu chủ nhân giữa chừng (cột trái kéo được, nền dòng diff tràn mép, soát nút bo góc). Không đụng `apps/core`, `apps/shell`, `apps/mac`, `apps/android`.

### Đã làm

- **Git ghi (chỉ khi chủ nhân bấm)**: `GitSource` thêm `diff_side`, `branches`, `stage`, `unstage`, `apply` (hunk, `--cached` / `--reverse`), `discard`, `commit`, `switch_branch` (mặc định `Unavailable`). `ProcessGitSource` chạy ở `background_spawn`, lệnh ghi chỉ `add`, `restore`, `rm --cached`, `apply`, `clean -f` 1 file untracked, `commit -m` (timeout 60s), `switch` (tên qua `is_valid_ref_name`); chạy ở top-level repo (`rev-parse --show-toplevel`, cache), lỗi trả 3 dòng stderr đầu. Không `push`, `reset`, `--force`. Changes: nút stage / bỏ stage từng file + tất cả, segmented Chưa stage / Đã stage, nút Stage đoạn / Bỏ stage đoạn / Bỏ đoạn trên dòng hunk, ô commit + nút "Commit (N)" (`Ctrl+Enter`), chip nhánh mở menu đổi nhánh. Bỏ thay đổi file / đoạn và đổi nhánh khi còn thay đổi chưa commit phải qua hộp xác nhận. `busy` khoá nút khi git đang chạy.
- **Ghi chú theo dòng (O10)**: bấm dòng diff để chọn, Shift + bấm mở rộng dải, ô ghi chú (Enter lưu, Esc huỷ), thanh ghi chú (đếm, xoá từng cái, Xoá hết, nhãn "đã đổi" khi snippet không còn trong diff). "Gửi cho agent" dựng prompt (snippet 4 dòng x 200 ký tự, max 6000) rồi gọi `PaneInput::insert` (dán, không Enter, DCM-005) chỉ khi bấm; nhiều pane agent cùng repo thì hiện menu chọn.
- **Syntax highlight** (`ui/syntax`, subagent viết): swift, kotlin, rust, ts, js, json, md, yaml, toml; `line_states` chạy nền 1 lượt khi mở file / diff, chỉ tokenize dòng đang thấy, dòng > 4096 byte bỏ qua; test 2 MB và UTF-8 lạ không panic. Màu từ token `syn-*`, kéo lightness tới contrast ≥ 3.2 trên surface cả 3 theme.
- **Changes tự tải lại**: `RepoWatcher` (`FsWatcher` = crate `notify` đệ quy, thread riêng gom 400 ms, max 2s, bỏ `target`, `node_modules`, `.git/objects`...; `.git/index`, `HEAD`, `refs` vẫn tính), không poll.
- **Windows (`os/`, subagent viết, `cfg(windows)` sau trait)**: toast WinRT (`toast_xml` thuần có test, tag / group theo session / project, chỉ nút Open), tray icon (cửa sổ message-only, tooltip + icon badge số chờ `badge_rgba`, menu Mở / Thoát, click trái hiện cửa sổ, dựng lại khi Explorer restart), single instance (mutex `Local\orrery-win-<hash8>`, instance sau gửi `WM_COPYDATA` rồi thoát), DWM dark titlebar + màu caption / chữ theo theme (Win11), AUMID, `build.rs` nhúng icon + VERSIONINFO (chỉ khi host và target đều Windows). Root nối qua `app/os_hub.rs`; ngoài Windows là `NoopShell` + `LogNotifier`.
- **Settings**: cột trái General / Shortcuts / About. Shortcuts là danh sách chỉ đọc dựng từ `keymap::bindings()` (gộp theo action + phạm vi, nhãn `keys.*` en + vi có test). About: phiên bản, bản build, bộ UI, file cài đặt, mục trợ giúp ngắn. Cửa sổ 680 x 480.
- **Wrap / cuộn ngang** (`kit::code_view`, nút ở header Files + Changes, `Alt+Z`, lưu prefs `code_wrap`): wrap dùng `list` (cao thay đổi), tắt wrap dùng `uniform_list` cuộn ngang theo dòng dài nhất.
- **Yêu cầu chủ nhân giữa chừng**:
  - `kit::resizable_split` (mac `ResizableSplit`): cột trái mặc định 220, min 160, max 45%, kéo seam 1px (vùng bắt 8px), đúp click trả về mặc định, lưu `changes_side` / `files_side` trong prefs, ẩn / hiện bằng nút + `Ctrl+B`. Hàng file: tên + thư mục mờ cắt giữa, tooltip đường dẫn đầy đủ (có "đổi tên từ").
  - Nền dòng diff / dòng chọn / dòng đích tràn mép (gutter + code tới mép phải, wrap bật hay tắt), bo 0, không khe; gutter đậm hơn (`row_fill`, test 3 theme). Đo pixel ảnh: cột x = mép phải có nền trừ / cộng liền nhau.
  - Soát nút bo góc: nền, viền, bo trên cùng 1 div; viền chỉ còn ở Secondary (bỏ viền trùng màu nền ở Primary / Danger / tắt); `segmented` bỏ `overflow_hidden` (GPUI cắt theo hình chữ nhật nên nền segment lòi góc vuông ở 2 đầu), thay bằng khung có padding + segment bo riêng; tab chỉ có viền khi active. Thêm `--page=gallery` chụp mọi trạng thái nút.
  - Không tự mở Changes khi session xong lượt: thêm chip "Xem thay đổi (N)" ở header pane session (session local có diff), chỉ mở khi bấm.

### Test

- `cargo test -j 4`: **183 pass, 1 ignore** (lib 163, `arch` 5, `ui_flows` 5, `ui_round3` 6, `ui_round4` 4: stage + commit chỉ khi bấm, discard / switch chờ xác nhận, ghi chú chỉ gửi khi bấm + menu nhiều pane, watcher tick tải lại + cột trái lưu prefs). Unit mới: parse branch / commit, ref name, `DiffPatch`, repo git tạm thật (stage hunk, unstage hunk, discard, switch, commit rỗng bị từ chối), lệnh ghi chỉ trong danh sách cho phép, watcher lọc + gom + tick thật, prompt / stale, `merge_highlights`, `row_fill`, `clamp_side`, `middle_ellipsis`, syntax 30 test, os 14 test.
- `cargo clippy -j 4 --all-targets`: 0 cảnh báo. `cargo fmt --check` sạch. Chỉ build debug.
- `cargo clippy --target x86_64-pc-windows-msvc --all-targets`: 0 cảnh báo, nhưng phải đặt `llvm-rc` giả lên PATH (build.rs của `gpui-pre` cần llvm-rc để nhúng manifest; máy mac không có). Chỉ là check, chưa link.

### QA (ảnh ngoài repo, `/private/tmp/claude-501/s/735000351143/scratchpad/win-r4/`)

Tốt nhất: `changes-light-vi.png` (fixture: cột trái hẹp, tên + thư mục cắt giữa, nút stage, Chưa stage / Đã stage, Stage đoạn / Bỏ đoạn, ô commit), `live-changes-dark-en.png` (core dev thật port 4517 + demo fixture, `git status` thật 852 file, Commit (194)), `live-files-galaxy-vi.png` (file Rust có màu syntax, nền đen), `gallery-galaxy.png` (mọi trạng thái nút). Thêm `gallery-orrery-light.png`, `gallery-orrery-dark.png`, `settings-shortcuts-galaxy.png`. Phiên hết quota xem ảnh: kiểm bằng OCR Vision + lấy mẫu pixel (nền dòng tràn mép phải, gutter đậm hơn dòng, galaxy `#000000`, có pixel màu syntax). Đã dừng core + demo fixture theo PID, port 4517 trống, xoá data / prefs / cache tạm.

### Còn thiếu

- `PaneInput::insert` thật (host-core P5); core dev hiện báo "Chưa nối pane-input".
- Ghi chú diff chỉ giữ trong bộ nhớ của tab Changes (DCM-004 lưu theo repo chưa làm); chưa có ghi chú trong chế độ split diff (chỉ có inline).
- Commit chưa có Amend, Cancel (kill git) và secret guard (SGD-001); đổi nhánh chưa tạo nhánh mới.
- Mac round 4 có thêm worktree mới trong Session mới, Settings Accounts, thông báo security: chưa làm ở Windows.
- Menu tray chữ cứng tiếng Anh, chưa qua i18n; protocol `orrery://` chưa đăng ký (toast bấm Open cần nó); manifest của app chưa nhúng vì `gpui-pre` đã nhúng manifest id 1 (bật bằng `ORRERY_WIN_MANIFEST=1` nếu cần).
- Trạng thái hover / pressed của nút không chụp được offscreen; cần chủ nhân xem bằng mắt trên máy.
- `index-check` còn 2 lỗi cũ (report WP-01.7, WP-01.9), không thuộc `apps/win`.

### Kiểm trên Windows (thêm cho Round 4)

- Build thật (`cargo build`): llvm-rc / rc.exe chạy, không trùng resource manifest; icon exe + Details có VERSIONINFO.
- Tray: icon hiện (vòng lặp GPUI có dispatch message cho cửa sổ message-only), click trái hiện cửa sổ, menu phải đúng chỗ con trỏ, badge số chờ đúng cỡ + nền trong suốt, về 0 thì icon gốc, Explorer restart thì icon trở lại, thoát không để icon ma.
- Single instance: lần mở thứ 2 thoát, lần đầu nhận `ShowMain` / `OpenSession` và lên foreground.
- Titlebar: dark / light theo theme đang chọn sau khi GPUI tự đặt theo OS; màu caption / chữ trên Win11 (build ≥ 22000), Win10 chỉ dark / light.
- Toast: AUMID + `DisplayName` trong HKCU, toast thay thế nhau theo session, nút Open.
- `git apply --cached` qua stdin trên Git for Windows (CRLF, `core.autocrlf`), `git switch` khi file đang mở bị khoá; `notify` (ReadDirectoryChangesW) với repo lớn.
- `Ctrl+B`, `Alt+Z`, `Ctrl+Enter` không bị IME / hệ thống nuốt; kéo seam cột trái với DPI khác nhau.

## Round 5 (15/12/2026)

Mục tiêu: theo kịp mac round 4, P4 Monitor parity (Quỹ đạo, Usage, chi tiết session, rail), đo hiệu năng 30 session x 6 agent. Không đụng `apps/core`, `apps/shell`, `apps/mac`, `apps/android`.

### Đã làm

- **Theo kịp mac round 4**:
  - Worktree mới trong Session mới: tên nhánh kiểm bằng `is_valid_ref_name`, thư mục `<repo>-wt/<branch>` (`/` thành `-`), chỉ khi bấm Tạo mới chạy `git worktree add [-b]` (thêm `worktree` vào lệnh ghi, timeout 130s, thư mục đã có thì từ chối), lỗi git hiện ở chân hộp thoại, xong thì mở session ở worktree đó. Bỏ `claude --worktree`; mọi agent local đều dùng được.
  - Thông báo security: chờ xin quyền (`waitingFor` có `permission` hoặc câu hỏi kind Permission) là `NotifyKind::Security`, bỏ qua giới hạn 3 / phút / project và không gom, id riêng mỗi lần, thread `security`, toast `scenario="reminder"` (ở lại tới khi chủ nhân tắt). Nút Open của toast qua i18n.
  - Settings: trang Accounts (placeholder như mac: máy này đang dùng, nút Thêm account tắt kèm tooltip).
  - Ghi chú diff lưu theo repo (`vm/notes.rs`, `<prefs>/diff-notes-v1/<fnv repo>.json`, max 100, ghi nền); mở lại Changes thì nạp lại, ghi chú của file không còn thay đổi hoặc snippet đã khác được đánh "đã đổi".
  - Menu tray qua i18n (đổi ngôn ngữ thì cập nhật ngay), đăng ký `orrery://` ở HKCU (`cfg(windows)`, chỉ bản release hoặc `ORRERY_WIN_PROTOCOL=1`, để bản debug không giành protocol của app thật).
- **Quỹ đạo** (`features/orbit`, rail có dòng "Quỹ đạo", `Ctrl+Shift+O`, palette): mọi session của mọi máy, gom lane theo máy + project (lane có session cần bạn lên đầu, ghim lên đầu lane), dòng tóm tắt "N đang chạy, M cần bạn". Mỗi session: trạng thái icon + chữ + màu (đang chạy hiện tên tool), agent, tên, ghim, nhánh, model, số agent, dải timeline tool 10 phút từ `tool.span`, tuổi; chờ / lỗi có nền màu (`kit::status_row`). Cây agent dưới session (mở sẵn khi có agent đang chạy, gập được). Lọc Tất cả / Cần bạn / Đang chạy / Rảnh / Xong có số, lọc Claude / Codex, ô tìm bỏ dấu tiếng Việt (tên, project, nhánh, máy).
- **Chi tiết session** (bấm dòng, Esc đóng): tag trạng thái, ô "Đang chờ: …", nút Mở pane, Xem thay đổi (N) (chỉ local có diff), ghim; agent (cây + tool), timeline tool theo từng agent (30 phút, đang chạy / xong / lỗi), file đã đụng (từ `path` + `access` của span, sửa trước, đường dẫn tương đối project), hoạt động gần nhất. Chọn không mở pane; pane chỉ mở khi bấm nút.
- **Usage** (`features/usage`, `Ctrl+Shift+U`, bấm quota ở statusbar): limit 5h / 7d của Claude, Codex (% + reset sau, plan), token hôm nay / 7 / 30 ngày, theo ngày 14 ngày, theo model, theo project. Chỉ số từ `usage.reset` / `usage.updated` / `limits.updated`; chưa có thì empty state; không ước tính chi phí.
- **Dữ liệu**: DTO thêm `tool.span`, `toolSpans.data`, `usage.*`, `resetsAt`, `plan`; state giữ max 4000 span (upsert theo id, bỏ theo terminal), `UsageState`. Dev core gửi `toolSpans.get` (2 giờ) khi nối và gửi lệnh `terminal.alias` / `terminal.dismiss` (đọc timeout 250 ms để chen lệnh ghi).
- **Rail parity**: chuột phải session mở menu (Mở pane, Đổi tên inline Enter / Esc qua `terminal.alias`, Ghim / Bỏ ghim lưu prefs, Xem thay đổi, Xem trong Quỹ đạo, Đóng pane…, Xoá khỏi danh sách… cho session đã xong). Đóng / xoá luôn qua hộp xác nhận (`app/confirm.rs`), session đang chạy có câu "đóng pane không dừng agent".
- **Hiệu năng**: `--load=30x6` (30 session x 6 agent, 1440 span, churn mỗi 300 ms). Test `tests/perf_orbit.rs`: derive Quỹ đạo 2.6 ms / lần (218 dòng), cập nhật (áp batch + refresh view) 4.2 ms, frame (layout + paint cả cửa sổ) 2.8 ms, bản debug; budget test 25 / 60 ms. Usage chỉ derive lại khi `usage.rev` / limit đổi (hoặc sau 30s).
- Kit mới: `status_row`, `timeline_strip`, `seg_color`, `context_menu`; token `TIMELINE_H`, `STRIP_W`, `STATUS_W`, `DETAIL_W`, `MENU_W` …; icon `account`, `orbit`, `chart`, `more`, `filter`, `trash`. i18n en + vi: 93 khoá mới (prefix `orbit.`, `usage.` vào test arch; `vm/dto.rs` bỏ qua vì chứa tên event wire).

### Test

- `cargo test -j 2` (CPU máy cao nên giảm luồng): **216 pass, 1 ignore** (lib 187, `arch` 5, `perf_orbit` 2, `ui_flows` 5, `ui_round3` 6, `ui_round4` 4, `ui_round5` 7: Quỹ đạo chọn không mở pane + nút mở, lọc / tìm bỏ dấu / ghim, rail đổi tên + ghim + đóng chờ xác nhận, Usage đúng tổng bucket hôm nay và rỗng khi nguồn không có, worktree mới chỉ chạy git khi bấm Tạo, xin quyền bỏ qua giới hạn, ghi chú diff còn sau khi mở lại).
- `cargo clippy -j 2 --all-targets` và `--features qa-shot`: 0 cảnh báo. `cargo clippy --target x86_64-pc-windows-msvc --all-targets` (llvm-rc giả trên PATH): 0 cảnh báo. `cargo fmt` sạch. Chỉ build debug.

### QA (ảnh ngoài repo, `/private/tmp/claude-501/s/735000351143/scratchpad/win-r5/`)

Tốt nhất: `orbit-detail-galaxy-vi.png` (fixture + máy ghép, chi tiết t-rail: agent, timeline 3 lane, 3 file, hoạt động), `live-orbit-dark-vi.png` (core dev thật port 4517, `CCM_DATA_DIR` tạm, demo fixture 6 session x 3 subagent), `usage-dark-vi.png` (3 limit + reset, token 3 mốc, 14 ngày), `orbit-load-dark-en.png` (30 x 6). Thêm `orbit-light-en.png`. Phiên hết quota xem ảnh: kiểm bằng OCR Vision + histogram màu (đủ chữ vi / en, có pixel màu working / waiting / error / done, galaxy `#000000`). Đã dừng core + demo fixture theo PID, port 4517 trống, xoá data / prefs tạm.

### Còn thiếu

- Không có kill process cho session của core (core chưa có lệnh, PTY thuộc host); "Đóng" chỉ đóng pane. Session mở bằng app (tab Local) vẫn kill cây process khi đóng tab như trước.
- Đổi tên với máy ghép bị ẩn (chưa có kênh lệnh SPEC-11). Ghim chỉ lưu trên máy này.
- Board 4 cột (MON-002/003), command panel (MON-028), banner vắng mặt (MON-030), compact view (MON-032), snooze, peek, chọn nhiều, kéo thả trong rail (RAIL-014..022), rail 3 chế độ theo bề rộng: chưa làm (O1 đã thay bằng cây). Context meter, cost: không hiện (không có số tin cậy).
- Timeline phụ thuộc `tool.span` của core; Codex không có path nên "file đã đụng" trống với Codex (đúng §11ar).
- Hover / pressed của menu chuột phải không chụp được offscreen.

### Kiểm trên Windows (thêm cho Round 5)

- `orrery://` trong HKCU trỏ đúng exe, bấm Open trên toast chạy instance 2 rồi chuyển `WM_COPYDATA` sang cửa sổ chính mở đúng session; bản debug không ghi registry.
- Toast security `scenario="reminder"` ở lại trên màn hình, nút Open đúng ngôn ngữ; tray menu đổi chữ khi đổi ngôn ngữ.
- `git worktree add` trên Git for Windows với đường dẫn `C:\…\repo-wt\branch`, thư mục có dấu cách.
- Menu chuột phải (anchored) gần mép màn hình / DPI khác nhau; `Ctrl+Shift+O` / `Ctrl+Shift+U` không bị IME nuốt.
- Đo lại `--load=30x6` bản release trên DirectX (frame khi cuộn Quỹ đạo, CPU idle với churn 300 ms).

## Round 6 (15/12/2026)

Mục tiêu: cùng phạm vi mac round 6 (board, compact, command panel, banner, snooze, ghi chú, rail peek / chọn nhiều / kéo ghim / 3 bề rộng, workspace P5). Không đụng `apps/core`, `apps/shell`, `apps/mac`, `apps/android`.

### Đã làm

- **Board** (Quỹ đạo, segmented Danh sách / Board, lưu `orbit_board`): 4 cột Đang chạy / Cần bạn / Lỗi / Xong (`vm/board.rs::board`, idle / ended / stale vào Xong), mỗi cột `uniform_list`; cột rỗng thu thành strip 40 px (icon + số), bấm mở / thu. Thẻ đầy đủ 2 dòng (trạng thái icon + chữ + màu, provider, project, tool / lý do chờ, tuổi, ghim / snooze / ghi chú) hoặc thẻ gọn 1 dòng (nút `orbit-density`, lưu `board_compact`). Bấm thẻ chỉ chọn + chi tiết, không mở pane. Lọc / tìm áp cả board. Không có session thì empty state.
- **Compact view** (`Ctrl+Shift+M`, palette): ẩn rail + status bar, ép trang Quỹ đạo ở board; nút "Phóng to" hoặc Esc (khi không có gì đang chọn) để thoát.
- **Command panel** (MON-028): thanh "Lệnh đang chạy: N, lâu nhất 9m: npm run qa" + bảng session / lệnh (mono, cắt 120) / tool / thời gian / nút mở pane; dòng chờ nền warning + icon Shield + chữ "Đang chờ"; ẩn khi 0 lệnh; phím `` ` `` (không khi đang gõ ô tìm, không modifier), lưu `commands_open`. Nguồn: `currentTool` + `currentToolSummary` + `currentToolStartedAt` (thêm vào DTO Agent).
- **Banner vắng mặt** (`vm/away.rs`): mất focus cửa sổ thì ghi trạng thái, quay lại sau ≥ 2 phút mới hiện: số phút, chip session đang chờ + đã xong (bấm mở pane), facts started / ended / agent xong / lỗi từ activity, nút đóng.
- **Banner xung đột port**: `resources.conflicts` (DTO mới `PortConflict`), hiện 15 phút sau lần lỗi: "Port X của <session> đang bị <process> (pid, session) giữ", nút Mở session + Bỏ qua (nhớ theo `session|port|at`).
- **Snooze** (menu rail khi session cần bạn: 15 phút / 1 giờ / bỏ): `vm/marks.rs::Snoozes` (tự nhả khi hết hạn hoặc `statusSince` đổi), gửi `terminal.snooze` cho core, đọc thêm `snapshot.snoozes` + `snooze.updated`. Session snooze không tính vào số "Cần bạn" (rail, palette project), ẩn khỏi Inbox chưa làm (xem Còn thiếu), board xếp cuối cột kèm icon.
- **Ghi chú session**: menu "Ghi chú…" sửa inline trên hàng rail (Enter / Esc). Session local: patch `note` + gửi `terminal.note` (core có sẵn); máy ghép / không có kênh lệnh: lưu local `prefs.notes` (max 200). Icon ghi chú trên rail, board; nội dung trong peek.
- **Rail**: 3 bề rộng full 264 / gọn 208 (ẩn hàng agent, icon agent, tag model) / chỉ icon 48 (chỉ hàng session, tooltip tên + trạng thái), nút `rail-mode` + `Ctrl+Shift+B`, lưu `rail_mode`. Peek: rê 400 ms (grace 120 ms) hiện thẻ 288 px (trạng thái, tool + thời gian, câu chờ cắt 120, ghi chú, hoạt động gần nhất, nút Mở pane); không mở pane; đóng khi cuộn, bấm, rời chuột. Chọn nhiều: Ctrl (mac Cmd)+click bật / tắt, Shift+click chọn dải, Esc bỏ; chuột phải trên vùng chọn ≥ 2 mở menu Ghim tất cả / Bỏ ghim / Đóng pane… (một hộp xác nhận cho cả nhóm) / Bỏ chọn. Kéo thả hàng đã ghim để đổi thứ tự (`pin_order`, lưu `prefs.pinned` theo thứ tự).
- **Workspace P5**: mở lại pane vừa đóng `Ctrl+Shift+T` (stack 10, về đúng nhóm + vị trí, shell local mở lại thành shell mới ở cùng cwd, session đã biến mất bị bỏ qua; "Terminal mới" chuyển sang `Ctrl+Alt+T`); tổng quan pane `Ctrl+Tab` (lưới thẻ theo MRU, mũi tên / Tab / Enter / Esc, thả Ctrl là chuyển); focus mode `Ctrl+Shift+Enter` theo tab (ẩn rail + nhóm khác, chip "Thoát focus"); layout có tên: palette "Lưu layout" (hộp tên), "Mở layout: X", "Xoá layout: X" (xác nhận), max 20 (`vm/layouts.rs`), khôi phục giữ nguyên shell đang chạy (dùng lại TabId), bỏ session không còn; đi tới project `Ctrl+Alt+P` (palette Projects: số cần bạn / tổng, nhánh; Enter về tab gần nhất của project, không có thì mở session cần bạn nhất, không có session thì shell local ở thư mục project).
- **Kit**: `banner`, `sidebar_w`, `floating` (context_menu dựng trên nó), `menu_item` có pressed (`active` = `fill_strong`); icon mới `snooze`, `board`, `grid`, `layout`, `focus`, `expand`, `list`; token `RAIL_COMPACT`, `RAIL_ICONS`, `PEEK_W`, `BOARD_*`, `OVERVIEW_*`, `CMD_*`, `BANNER`. i18n en + vi: ~70 khoá mới (prefix `away.`, `port.`, `layout.` vào test arch).
- Cờ QA mới: `--board`, `--compact`, `--rail=full|compact|icons`, `--peek=<sid>`, `--multi=a,b`, `--focus`, `--away`, `--overlay=projects|layout|overview`.

### Test

- `cargo test -j 4`: **234 pass, 1 ignore** (lib 198, `arch` 5, `perf_orbit` 3, `ui_flows` 5, `ui_round3` 6, `ui_round4` 4, `ui_round5` 7, `ui_round6` 6: board + command + compact không mở pane, snooze bỏ khỏi đếm + ghi chú core / local, rail 3 chế độ + chọn nhiều + ghim hàng loạt + đổi thứ tự ghim, peek không mở pane, mở lại pane + tổng quan + focus + lưu / mở / xoá layout + đi tới project, banner vắng mặt + port).
- Hiệu năng (debug): derive Quỹ đạo 30 x 6 2.5 ms, update 5.7 ms, frame 5.4 ms; board + rail gọn (update + frame) 10.2 ms, budget 60 ms.
- `cargo clippy --all-targets` (host, `--features qa-shot`, `--target x86_64-pc-windows-msvc` với llvm-rc giả): 0 cảnh báo. `cargo fmt --check` sạch. Chỉ build debug.

### QA (ảnh ngoài repo, `/private/tmp/claude-501/s/735000351143/scratchpad/win-r6/`)

Tốt nhất: `board-galaxy-vi.png` (board 4 cột + chi tiết + command panel 4 lệnh + banner port, nền `#000000`), `compact-dark-en.png` (compact: không rail / status bar, nút Expand), `rail-peek-light-vi.png` (rail gọn + peek + banner vắng mặt), `rail-icons-multi-dark-vi.png` (rail chỉ icon + tổng quan pane). Thêm `projects-galaxy-en.png`, `focus-light-en.png` (focus mode + hộp lưu layout), `live-board-dark-vi.png` (core dev thật port 4517, `CCM_DATA_DIR` tạm, 0 session: "Trực tiếp" + empty state). Kiểm bằng OCR Vision + histogram màu (phiên hết quota xem ảnh). Đã dừng core theo PID, port 4517 trống, xoá data / prefs tạm.

### Còn thiếu

- Inbox chưa ẩn session đang snooze (chỉ rail, palette, board, đếm cần bạn); thông báo OS chưa bỏ qua snooze. Snooze chỉ cho session local.
- Hover / pressed của menu chưa chụp được offscreen (đã có style `active`).
- Peek mở bằng phím `i`, Shift+mũi tên mở rộng chọn, kéo hàng sang workspace (RAIL-020/021), Alt+mũi tên đổi thứ tự project: chưa làm.
- Overview chưa có ô lọc và tail terminal (KEY-006), chưa che nội dung khi share mode. Layout chưa có "mở khi khởi động" và "tự chạy agent" (LAY-007): shell khôi phục là shell trống.
- Compact chưa có cửa sổ phụ mở từ tray (MON-032), chưa nhóm "Đang chờ" chữ lớn (MON-033).
- Banner port: "Mở session" mở pane của session bị lỗi, chưa có dialog Resources (P11).

### Kiểm trên Windows (thêm cho Round 6)

- `Ctrl+Tab` / thả Ctrl (ModifiersChanged) trên Windows, `Ctrl+Shift+Enter`, `Ctrl+Alt+P`, `Ctrl+Alt+T` không bị AltGr / IME nuốt; phím `` ` `` trên layout bàn phím không phải US.
- Peek (anchored) gần mép dưới màn hình, DPI 125 / 150 %; kéo thả hàng ghim trên rail.
- Hiệu năng board 30 x 6 bản release trên DirectX, CPU idle khi rail chỉ icon.

## Round 7 (15/12/2026)

Mục tiêu: app win chạy trên core thật in-process qua `host_core::facade` (A) + gap round 6 (B). Không sửa `host-core`, `ffi-swift`, `core-vm`, `core-http`, `term-core` (agent WP-06.0 đang sửa `facade.rs` / `term_hub.rs`), không đụng `apps/core/Cargo.*`, `apps/mac`, `apps/shell`, `apps/android`.

### Đã làm

- **Core in-process**: `host-core` là path dep (feature `host`, bật mặc định). `CoreSource` (thread riêng): `ShellConfig::from_env` -> `facade::prepare` -> `attach(WinUi, WinEffects)` -> `boot` (lỗi: Offline + backoff max 10s, thử lại) -> `monitor_attach` (snapshot + frame cùng định dạng WS, dùng lại `parse_frame`) -> Live; lệnh `CoreCommand` (`terminal.alias` / `note` / `snooze` / `dismiss`, `toolSpans.get`) qua `monitor_send`. `CoreSlot` giữ core + `MonitorGuard` + `TermHub`, `wait_hub` chờ boot bằng Condvar; `on_app_quit` gọi `facade::shutdown` (serve + PTY host dừng, port trả lại). Nguồn mặc định = core thật; `ORRERY_SOURCE=dev` hoặc `--source=dev` / `--core=addr` giữ `DevCoreSource`; `--fixture` như cũ.
- **Env riêng** (`vm/core_env.rs`, đặt trong `main` trước mọi thread): `CCM_DATA_DIR` = `~/Library/Application Support/ccm-native-win-dev` (Windows: `%APPDATA%\ccm-native-win-dev`), `CCM_PORT` = 4437 (cả khi người dùng đặt 4317 / 4419 / 4427), `CCM_KEYRING_SERVICE` = `Orrery Win Dev`.
- **HostUi / UiEffects** (`app/host_bridge.rs` + `app/host_pump.rs`): `emit("ccm:select")` mở session + hiện cửa sổ; `notify` qua `os::notifier` sẵn có (toast Windows / log); clipboard chữ, confirm (`window.prompt`), pick / save (`prompt_for_paths` / `prompt_for_new_path`), `open_url` (chỉ http/https), `open_path`, `reveal`, `quit`, Settings / About từ `open_dialog`; gọi từ thread core thì chờ main thread (clipboard max 2s, hộp thoại max 300s), gọi từ UI thread trả rỗng (không deadlock). `window_focused` theo `observe_window_activation`.
- **Terminal qua TermHub**: `TermSession` có backend `RemotePty` (+ `TermFeed`); tab session có `processId` -> `owners` -> `Attach { view: false }` (đóng tab = detach); shell mới -> `TermOpen::Shell` của PTY host (đóng tab = kill), hub lỗi thì quay về `portable-pty` local. Session chạy ngoài PTY host của core này (vd trong app Orrery thật) hiện empty state "chạy ngoài terminal của Orrery". DTO `Terminal` thêm `processId` / `parentProcessId`.
- **B1 snooze**: Inbox bỏ thẻ chờ của session local đang snooze (`hide_snoozed`), thông báo OS bỏ qua (`notify_hub::inputs`); hết snooze hiện lại.
- **B2 phím rail**: `Ctrl+Shift+R` focus rail; ↑ ↓ chọn (không mở pane), Shift+↑ ↓ mở rộng chọn, `i` bật / tắt peek, Enter mở, Alt+↑ ↓ đổi thứ tự project (`prefs.project_order`, max 200).
- **B3 kéo hàng rail vào workspace**: mọi hàng session kéo được (`kit::DraggedSession`); thả lên tab strip / thân pane = mở trong nhóm đó (đã mở thì chuyển sang), thả mép trái / phải = nhóm mới, thả vào workspace trống = mở; thả lên hàng ghim vẫn đổi thứ tự ghim.
- **B4 overview**: gõ để lọc (bỏ dấu, Backspace, Esc xoá lọc rồi mới đóng, không còn tự chuyển khi thả Ctrl sau khi gõ), thẻ có tail 3 dòng cuối của terminal (cắt 48 ký tự), thẻ cao 148.
- **B5 layout mở khi khởi động**: palette "Mở khi khởi động: X" / "Thôi mở khi khởi động: X" (`prefs.start_layout`, xoá layout thì bỏ); lúc mở app chờ dữ liệu đầu max 5s rồi khôi phục, chỉ khi workspace trống và không có `--open` / `--shell`.
- i18n en + vi: 7 khoá mới. Cờ QA: `--source=`, `--overlay=overview --query=<lọc>`.

### Test

- `cargo test -j 2`: **251 pass, 1 ignore** (lib 210, `arch` 5, `core_host` 1: boot core thật port tự chọn + data dir tạm, Live, lệnh, shell qua PTY host echo `orrery-42`, shutdown trả port; `ui_round7` 4: snooze khỏi Inbox + thông báo, phím rail ↑ ↓ / Shift / `i` / Alt / Enter, thả session vào nhóm / mép, overview lọc bằng phím + layout mở khi khởi động; các file round trước giữ nguyên).
- `cargo clippy --all-targets` host và `--features qa-shot`: 0 cảnh báo ở `orrery-win` (host-core có 1 cảnh báo deprecated của chính nó, không sửa). `--target x86_64-pc-windows-msvc --no-default-features` (llvm-rc giả): 0 cảnh báo. `cargo fmt --check` sạch. Chỉ build debug.

### QA (ảnh ngoài repo, `/private/tmp/claude-501/s/735000351143/scratchpad/win-r7/`)

Tốt nhất: `live-core-shell-galaxy-vi.png` (core thật in-process port 4437, "Trực tiếp", rail session thật, tab zsh mở qua PTY host), `live-session-light-vi.png` (tab session thật: "Chưa gắn terminal" vì session chạy trong app Orrery thật), `overview-filter-galaxy-vi.png` (overview lọc "ra" + tail terminal). Thêm `live-board-dark-en.png` (board + lệnh đang chạy từ core thật). Kiểm bằng OCR Vision. `CCM_DATA_DIR` / prefs / cache tạm trong scratchpad, đã xoá; `pty.log` xác nhận shell spawn rồi bị kill khi tắt; không còn process / port 4437 của phiên này.

### Còn thiếu

- Cross-check Windows trên mac chỉ chạy được `--no-default-features`: `aws-lc-sys` (qua `ureq` / `rustls` của host-core) cần `windows.h`. Build có feature `host` phải chạy trên Windows thật (hoặc `cargo xwin`).
- Session chạy trong app Orrery thật không gắn được terminal (khác PTY host); chỉ session mở trong win app mới gắn. Agent mới (`TermOpen::Agent`) chưa dùng: lệnh launch có `program` vẫn chạy `portable-pty` local.
- `PaneInput` (trả lời Cần bạn, gửi ghi chú diff) chưa nối hub (cần attach `view: true` + chờ `Ready`, như `HubPaneInput` mac).
- HostUi: badge / tray_refresh / attention / withdraw / clipboard ảnh / capture / login item / `read_page_storage` / `font_installed` / `resource` trả rỗng. `emit` chỉ xử lý `ccm:select`.
- `AUMID` bản debug vẫn là `dev.ccm.orrery.shell` (trùng bundle app Tauri thật, xem sự cố mac trong DECISIONS): nên đổi sang id riêng trước khi chạy trên Windows có app thật.
- Overview: ô lọc nhận phím thô (chưa IME); chưa che nội dung khi share mode. Layout khôi phục shell trống, chưa "tự chạy agent".
- Peek mở bằng `i` đặt theo vị trí ước tính của hàng (không đọc scroll offset).

### Đề nghị API cho host-core (không tự sửa)

1. `facade::config_from(get: &dyn Fn(&str) -> Option<String>) -> Result<HostConfig, String>`: dựng config từ map env thay cho `std::env::set_var` trước khi boot (win + mac đang phải set env process).
2. Lối vào owner ngược: `TermHub::owner_of(pid)` hoặc trả `paneId` trong `TerminalSession` của monitor (khỏi gọi `owners` chặn 3s mỗi lần mở tab).
3. `TermEvent::Ready` có sẵn `replay` nhưng thiếu cỡ màn hiện tại; cần `cols` / `rows` để view không vẽ sai trước lần resize đầu.
4. Cờ trong `ShellConfig` / `HostConfig` để tắt MCP + desk khi chạy test headless (giảm thời gian boot, không ghi `orrery-mcp.json`).
5. Tách TLS khỏi đường build tối thiểu (feature cho `ureq` / `tokio-tungstenite` rustls) để cross-check Windows từ mac không cần `windows.h`.

### Kiểm trên Windows (thêm cho Round 7)

- Build `orrery-win` có feature `host` (aws-lc-sys, keyring windows-native, `windows =0.62.2` dùng chung), `cargo deny check licenses` với lock mới (thêm cả cây host-core).
- PTY host Windows (ConPTY qua `orrery-core.exe` cạnh exe hoặc `CCM_CORE_BIN`), shell hub mở + kill khi đóng tab, `owners` với pid Windows.
- `%APPDATA%\ccm-native-win-dev`, port 4437 không trùng app thật; thoát app trả port; toast từ `notify` của core.

## Round 8 (15/12/2026)

Mục tiêu: PaneInput + agent qua hub, HostUi còn trống, IME ô lọc overview + vị trí peek, bắt đầu SPEC-08b P8. Chỉ sửa `apps/win` (không đụng `apps/core`, agent khác đang sửa host-core / ffi-swift / core-vm / term-core).

### Đã làm

- **PaneInput qua hub** (`term/pane_input.rs::HubPaneInput`, gắn khi có `PaneHosts`): session -> pid (`PidBook`, đồng bộ từ VmModel) -> `owners` -> attach `view: true`, chờ `Ready` max 3s -> gõ -> detach. Trả lời "Cần bạn" chỉ khi chủ nhân bấm, chỉ 1 ký tự ASCII chữ / số, chỉ session local; ghi chú diff = bracketed paste (bỏ ký tự điều khiển, bỏ khoảng trắng cuối), không Enter. Inbox / Changes chạy ở nền, hiện "Đang gửi…" / "Đang dán…", bấm lại khi đang gửi bị bỏ qua.
- **Agent mới qua hub**: launch có `program` (Claude / Codex, model nếu khác default) mở `TermOpen::Agent` của PTY host core, đóng tab = kill; hub lỗi thì chạy `portable-pty` local như cũ. Review with Codex vẫn chạy local.
- **PTY host bản dev**: debug build đặt `CCM_CORE_BIN` = `orrery-core` mới nhất trong `apps/core/target/{debug,release}` khi chưa đặt. Lý do: bản release 11/11 chưa có multi-viewer, attach view không nhận phím (đã đo bằng test core thật).
- **HostUi**: `withdraw` (Windows: xoá toast theo tag + group), `badge` (overlay taskbar `ITaskbarList3`), `attention` (`FlashWindowEx`: Informational 1 lần, Critical tới khi focus, Stop tắt), `tray_refresh` + menu tray liệt kê session đang chờ (max 8, bấm mở session, bỏ session snooze), clipboard ảnh PNG (clipboard GPUI, chạy cả mac), `login_item` (HKCU `Run`, tên riêng bản debug; mac / dev trả `None`), `read_page_storage` (prefs win thành 1 khoá), `resource` (file cạnh exe, chặn `..`). Logic thuần ở `os/attention.rs`, `os/login.rs`, `app/host_extras.rs`; phần Windows sau `cfg(windows)` ở `os/win/{taskbar,login,tray,toast}.rs`.
- **Overview**: ô lọc là `TextInput` (IME, dán, caret); ← → chỉ chuyển thẻ khi ô trống. **Peek `i`**: đặt theo vị trí hàng thật (bounds list + offset cuộn + cao hàng đo được), ↑ ↓ cuộn hàng chọn vào tầm nhìn.
- **P8 (SPEC-08b) CLSH-001/002**: chip "Trùng file với session khác (N)" ở header pane khi file session này `edit` cũng bị session khác còn chạy `edit` (từ `tool.span`); bấm mở popover 3 file + "và N file khác", tên session kia. Fixture thêm span `s14`. Cờ QA `--clash=<sid>`.
- i18n en + vi: 6 khoá mới (`inbox.sending`, `changes.comment.sending`, `pane.clash*`).

### Test

- `cargo test -j 2`: **271 pass, 1 ignore** (lib 226; `core_host` thêm dán + phím qua hub vào shell thật của PTY host: đúng 1 lần, không chạy lệnh, phím `7` vào sau; `ui_round8` 4: agent qua PaneHost giả, map agent / review / shell, chip clash + popover chỉ khi bấm, ô lọc overview nhận IME + Esc; `ui_flows` / `ui_round4` chờ gửi nền).
- `cargo clippy --all-targets` host + `--features qa-shot`: 0 cảnh báo ở `orrery-win` (host-core vẫn 1 cảnh báo deprecated của nó). `--target x86_64-pc-windows-msvc --no-default-features` (llvm-rc giả): 0 cảnh báo. `cargo fmt --check` sạch. Chỉ build debug.

### QA (ảnh ngoài repo, `/private/tmp/claude-501/s/735000351143/scratchpad/win-r8/`)

Tốt nhất: `clash-galaxy-vi.png` (popover "File session khác đang chạy cũng sửa", "Cũng do Review SPEC-04 sửa"), `overview-ime-light-en.png` (ô lọc "lốg" có caret, còn 1 thẻ Update changelog), `live-core-shell-dark-vi.png` (core thật in-process port 4437, "Trực tiếp", tab zsh qua PTY host). Kiểm bằng OCR Vision (phiên đã hết lượt xem ảnh). `CCM_DATA_DIR` tạm trong scratchpad đã xoá; port 4437 trống sau khi thoát, không còn process của phiên.

### Còn thiếu

- Agent qua hub mở trong tab Local; chưa tự đổi tab sang session khi core thấy session mới (cần `paneId` / pid của Ready để nối, xem đề nghị 2).
- HostUi: `capture`, `font_installed`, `window_background` vẫn trả rỗng; `emit` chỉ `ccm:select`. Badge / tray chưa chạy thử trên Windows thật (chỉ cross-check clippy).
- Phím trả lời dùng key của câu hỏi (questions DTO); menu click của term-core chưa có qua façade.
- Overview chưa che nội dung khi share mode; layout khôi phục shell trống.
- P8 còn lại: clash bỏ qua file / toast / worktree (CLSH-003..005), overlap, limit resume, palette P8, prompts, turn review... P9-P11 chưa bắt đầu.

### Đề nghị API cho host-core (không tự sửa)

1. Giữ 1-5 của Round 7.
2. `TermEvent::Ready` của `TermOpen::Agent` / `Shell` trả thêm `pid` đã có, nhưng cần map ngược pid -> `terminal.id` của monitor (hoặc `paneId` trong `TerminalSession`) để tab Local chuyển thành tab session.
3. `facade::term_hub` + `TermPane::claim()` (PtyClient có `claim`) để attach view gõ được cả khi PTY host cũ chưa nhận input từ viewer; hoặc `TermHub::send_keys(owner, bytes)` 1 lần không cần attach.
4. Lối vào click menu của term-core qua façade (`menu_choices(owner)`) để "Cần bạn" lấy đúng phím từ màn hình thay vì DTO.
5. `pick_core_bin` ưu tiên bản `orrery-core` mới nhất của repo ở bản debug (win đang tự đặt `CCM_CORE_BIN`).

### Kiểm trên Windows (thêm cho Round 8)

- Overlay taskbar (`SetOverlayIcon`, cần COM đã init trên thread UI của GPUI), `FlashWindowEx`, menu tray có session chờ + bấm mở đúng session, xoá toast theo tag.
- HKCU `Run` bật / tắt từ Settings của core, không đụng tên `Orrery` của app thật ở bản debug.
- Clipboard ảnh PNG Windows (GPUI), IME tiếng Việt / Nhật trong ô lọc overview, peek `i` khi rail đã cuộn ở DPI 125 / 150 %.
- Agent mở qua ConPTY của PTY host (`claude.cmd` / `codex.cmd` qua shim).

## Round 9 (2026-12-15): SPEC-08b P8 còn lại, P9, P10, P11 (phần lớn)

### Đã làm (theo id spec)

- **Nền kênh core**: `vm/channels.rs` (`ChannelHub`, `request`, `Load<T>`, `ChannelError` Offline / NotPorted / Failed có notice i18n), `CoreChannels` gọi `host_core::ipc::dispatch` trong process (chờ core max 5s), `EventBus` nhận sự kiện core qua `route_emit` -> `UiCall::Event`. Fixture: `vm/fixture_channels.rs`.
- **P8**: CLSH-003 (bỏ qua file, max 200, dọn session đã đóng), CLSH-004 (menu "Worktree riêng" mở launcher theo repo), CLSH-005 (toast clash mới khi cửa sổ không focus, tắt được ở Settings). PQ-001/002/005/006/007/008 (picker: tìm bỏ dấu, lọc scope, biến `{branch}` `{project}` `{cwd}`, nhãn "Chỉ desktop", Enter chèn vào pane đang mở, không gửi). QUE-001..002, 004..009 (dialog hàng đợi theo pane, lưu prefs, tạm dừng, điền ngay, tự điền khi lượt working -> idle, chỉ dán, không Enter). PLN-001..005 (plan board: gom `PLAN-*` / `PROGRESS-*` / `SPEC-*` / `TODO-*`, gập, tick ghi file thật, đếm, tải lại, lỗi file đổi). SEC-001..004 (secret guard trước commit: nhóm theo file + loại, bỏ stage từng file, Huỷ primary / Vẫn commit danger, notice khi quét > 300 ms). PAL-005/006/007/008/009 (tab scope có số đếm, Tab / Shift+Tab đổi, tiền tố `>` `@` `:` `;` `#`, `;` mở picker prompt, khớp bỏ dấu). Thêm Resources dialog và DevTools (6 công cụ).
- **P9**: RUN (trang Run theo cwd pane đang mở: detect, cấu hình, thiết bị, Chạy / Dừng / Hot reload / Hot restart chỉ khi bấm, tiến độ build, log ảo hoá max 5000 dòng, nhóm crash + "Gửi cho agent" dán vào pane không Enter, lịch sử chạy). DEV (trang Devices: `dev-snapshot` + `avd-list` gộp, chọn nhiều, AVD chạy / khởi động lạnh / xoá và chạy có hộp xác nhận, thêm qua Wi-Fi bằng IP + mã 6 số, sự kiện `dev-event`).
- **P10**: Settings 11 trang (Chung, Giao diện, Workspace, Thông báo, Điện thoại (Remote), Thiết bị, Account, Tích hợp, Dữ liệu, Giới thiệu, Phím tắt), alias trang cũ, tìm cài đặt bỏ dấu + nhảy + nháy; Telegram (bước, bật, gửi thử), điện thoại, Remote (bật có xác nhận, thu hồi có xác nhận, danh sách máy + vai trò), account chọn, GitHub, DeepSeek, capture, backup, cập nhật, login item, awake, prompt CRUD, secret guard / queue tự điền.
- **P11**: DSK (trang Disk: volume, breadcrumb, danh sách + thanh size, bản đồ treemap squarify, tìm trong chỉ mục, quét + tiến độ, chọn -> Thùng rác / Xoá vĩnh viễn, core hỏi xác nhận native). History (heatmap 7x24, thống kê tool, session gần đây). QTA-001..004 (dự báo "đầy ~HH:MM" ở statusbar, cần resetsAt thật, không bịa số).
- Kit mới: `ui/kit/form.rs` (switch, checkbox, progress, bar, setting_row, section, table, stat, notice, modal, heat_cell, tile). 15 icon SVG mới. i18n tách `i18n/p8..p11` (en + vi, test cùng khoá, không trùng).

### Test

- `cargo test -j 2`: **383 pass, 1 ignore** (lib 332; `tests/ui_round9.rs` 6: Disk xoá đúng selection, Devices gộp + AVD cold, Run theo pane + crash dán không Enter, palette tiền tố + `;` mở picker, plan tick file thật, Settings tải kênh + NotPorted).
- `cargo clippy --all-targets` host, `--features qa-shot`, `--target x86_64-pc-windows-msvc --no-default-features` (llvm-rc giả): 0 cảnh báo ở `orrery-win` (host-core giữ 1 cảnh báo deprecated). `cargo fmt --check` sạch. Arch test: thêm prefix `secretGuard.`, `palette.`; bỏ `vm/secret_guard.rs` khỏi quét khoá (chuỗi mẫu `os.environ`).

### QA (ảnh ngoài repo, `/private/tmp/claude-501/s/735000351143/scratchpad/win-r9/`)

Tốt nhất: `disk.png` (2 volume, 9 thư mục + thanh size, ghi chú an toàn xoá), `run.png` (cấu hình app (debug) / (profile), 2 thiết bị, Chạy, tab Log / Crash / Lịch sử), `devices.png` (3 dòng gộp adb + AVD, Chạy / Khởi động lạnh / Xoá và chạy). Thêm: `plan.png`, `prompts.png`, `queue.png`, `devtools.png`, `set-remote.png`, `set-notify.png`, `set-accounts.png`, `disk-map.png`. Kiểm bằng OCR. Ảnh palette tab scope và chip quota chưa chụp được: cuối phiên cửa sổ GPUI không vẽ lại khung mới (render chỉ chạy lúc mở, có vẻ màn hình máy đã ngủ / khoá), các thay đổi này có test UI.

### Còn thiếu

- P8: AGT (turn review, commit footer), OVL, LIM, ATCH, NOT, CTX, CSD, PAD, HND, CMP, STAT, FLT; PQ-003/004 (nhập / xuất prompt), QUE-003 (sửa tại chỗ), PAL-010..016 (max 5 dòng / nhóm, tìm file, bucket session). Nút queue nằm trong palette / lệnh, chưa có nút trên ô nhập pane.
- P9: build release / APK gửi điện thoại (G14 / G16), capture, UI test, app data, perf, ghép QR, logcat riêng.
- P10: thêm tài khoản (cần pane login), ghép điện thoại bằng QR / wizard, nhắc nhở, office / uiGeneration (đã bỏ theo spec).
- P11: dọn dẹp, file trùng, ứng dụng, di chuyển, snapshot / lịch quét; Usage chưa có tab plan limits chi tiết.
- Resources: chưa kill process (cần đường xác nhận).

### Đề nghị API cho host-core (không tự sửa)

1. Event có kiểu: payload `run-event` / `dev-event` / `diskmap-*` hiện là JSON tự do; cần schema chung (hoặc DTO trong `ui-api`) để win / mac khỏi parse lặp.
2. `ccm:res-kill` có bước xác nhận phía core (như `diskmap-delete`) để UI native gọi an toàn.
3. Kênh nhập / xuất prompt (`prompts-import` / `prompts-export`) dùng hộp file native.
4. Remote: kênh tạo mã ghép + QR (`remote-pair-start`) cho wizard native.
5. Account: kênh mở pane đăng nhập (`accounts-login`) trả session id để UI theo dõi.
6. Tìm file theo project cho palette `#` (`files-search`, max 50, cắt ngắn).

### Kiểm trên Windows (thêm cho Round 9)

- `diskmap-delete` xác nhận native + Thùng rác (Recycle Bin), `diskmap-reveal` mở Explorer.
- Run: detect Flutter / Gradle với đường dẫn `C:\`, adb / emulator trong PATH, AVD wipe.
- Settings: login item HKCU, awake mode, Telegram gửi thử; Tab trong palette không bị ô nhập nuốt.

## Round 10 (2026-12-15): P8 agent, P9 release / device tools, P11 disk tools, kill process

### Đã làm (theo id spec)

- **Nền**: `ui/kit/sheet.rs` + `sheet_render.rs` (sheet dùng chung: tải chuỗi kênh, chọn nhiều, tab, ô nhập, QR, ảnh, tiến độ, xác nhận `window.prompt`, preselect), `ui/kit/qr.rs` + `vm/qr.rs` (crate `qrcode` 0.15). Chi tiết: `.code_index/win-agent.md`.
- **P8**: thanh agent trên pane (meter context CTX, chip limit LIM, chip quyền bị từ chối, chip queue, 7 nút). AGT turn review (`cp-state` / `cp-diff`, Diff, Hoàn tác qua `cp-restore`, Commit / Commit + push chỉ khi bấm, `scan: true`). CTX / CSD nguồn context + doctor, perm advisor (`perm-read`, rule tự nhập, `perm-allow` max 20). PAD notes (`notes-read` / `-write`, chỉ link workspace / http(s)). STAT session tools (`ext-project`, nháp, `ext-project-toggle`). OVL overlap (`overlap-files`, thử merge `overlap-dryrun`, nhắn session kia chỉ điền). ATCH (chọn file, dán ảnh, chèn path). CMP (prompt handoff / `/compact` / dòng resume, chỉ điền). LIM (điền ngay / hẹn giờ reset + 15s, dán không Enter). NOT CTX-003 (báo 1 lần khi vượt ngưỡng, cửa sổ không focus). FLT lọc rail theo status. QUE-003 sửa tại chỗ + nút queue trên pane. PQ-003/004 nhập (trùng: Giữ cả hai / Ghi đè / Bỏ qua) / xuất. PAL-010..016 (max 5 dòng / nhóm + "Hiện thêm", tab Files tìm file project, session xếp theo status).
- **P9**: G14 Build release (nút ở header Run + lệnh palette): preflight `release-build-plan`, APK / AAB chỉ bật khi green, hộp xác nhận rồi `release-build-start`; G16 "Gửi sang điện thoại" xác nhận rồi `release-send`. Capture (`dev-screencap`, copy, gửi path cho agent, cây UI, quay), UI test (`dev-ui-*`), Perf (`perf-*`), ghép adb Wi-Fi bằng QR (`dev-qr-start`), ghép điện thoại Orrery Remote bằng QR (`remote-pair-start`).
- **P11**: Dọn dẹp (`diskclean-*`, nhóm gợi ý tick sẵn), File trùng (`diskmap-dupes`), Ứng dụng (`diskapps-*`), Chuyển ổ (`diskmove-*`), Snapshot + lịch quét. Nút ở hàng công cụ trang Disk.
- **Resources**: Tiến trình theo RAM, kết thúc qua `diskram-kill` (core hỏi xác nhận native, dòng `lock` không chọn được).
- Cờ QA mới: `--disk-map` (Disk mở chế độ Map), `--agent=<tool>:<sid>`. Sửa theo host-core mới: `TermEvent::Resized` / `Marks` (không đổi `apps/core`).

### Test

- `cargo test -j 2`: **430 pass, 1 ignore** (lib 372; `tests/ui_round10.rs` 7: turn review + commit chỉ khi bấm + undo đúng path, resume dán không Enter, release không build khi preflight đỏ, clean quét nhóm tick + xoá đúng chọn, kill đúng target, queue sửa tại chỗ, palette max 5 + tìm file). Arch test: thêm `release.`, `agent.*` prefix, thư mục `i18n/r10`.
- `cargo clippy --all-targets` host, `--features qa-shot`, `--target x86_64-pc-windows-msvc --no-default-features`: 0 cảnh báo ở `orrery-win`. `cargo fmt --check` sạch. `npm run qa -- --no-e2e`: chỉ lỗi `lint-ui-strings` ở `apps/mac` (phiên khác).

### QA (ảnh ngoài repo, `/private/tmp/claude-501/s/735000351143/scratchpad/win-r10/`)

Tốt nhất: `release.png` (preflight 4 dòng OK / Warning, bản build gần nhất, Gửi sang điện thoại, Build APK / AAB), `turn.png` (3 file +133 -8, Diff / Undo, Commit message, Commit / Commit and push), `procs.png` (4 tiến trình, Orrery "Protected: self"). Thêm: `palette-scope.png` (tab All 50 / Sessions 8 / Files ...), `disk-map.png` (treemap + hàng công cụ), `clean.png` (2/4 nhóm tick sẵn), `pair.png` (QR, 10 phút), `agent-bar.png`. Kiểm bằng OCR (Vision). Chip quota không chụp được: fixture không có `resetsAt` nên chip không hiện (đúng luật không bịa số).

### Còn thiếu

- HND handoff sang trình duyệt (cần Browser pane); AGT chưa gợi ý message từ câu trả lời cuối; STAT-006 khởi động lại session `--resume`; ATCH chưa có thumbnail; PAL-015 đóng khi mất focus; LIM "tiếp tục ngay" chỉ dán.
- Ghép adb bằng QR: nhận biết "đã ghép" theo heuristic từ `dev-event`.
- P9 app data, file trên máy, logcat riêng, APK size; P10 thêm tài khoản, nhắc nhở.

### Đề nghị API cho host-core (không tự sửa)

1. Schema có kiểu cho `run-event`, `dev-event`, `diskclean-progress`, `diskmove-progress`, `diskmap-dupes-done`.
2. `dev-event` khi ghép QR xong: payload `{type: "qr-paired", id}` cố định.
3. `remote-changed` thêm trường `paired: {name}` để wizard đóng đúng lúc.
4. Tài liệu args tối thiểu của `git-push` (root, remote, branch).
5. Event tiến độ riêng cho release build (`release-event` với phase / percent) thay vì đọc log `run-event`.

### Kiểm trên Windows (thêm cho Round 10)

- `release-build-start` với Gradle wrapper `gradlew.bat`, đường dẫn có dấu cách; `release-send` qua LAN.
- `pick-files` hộp file native, dán ảnh clipboard (CF_DIB) ra PNG tạm.
- `diskclean-*` / `diskapps-*` (uninstaller MSI), `diskmove-*` (junction), `diskram-kill` xác nhận native.
