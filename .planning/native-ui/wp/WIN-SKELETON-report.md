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
