# SPEC-09: Test, QA, hiệu năng cho Orrery native (GPUI Windows, SwiftUI macOS)

Bản 1, 09/12/2026. Nguồn: `PLAN-native-ui.md` (mục 6, 7), `DECISIONS.md` (C15, C16), `research/R0-digest.md`, SPEC-00 đến 04. SPEC-05 / 06 / 07 chưa có lúc viết: chỗ phụ thuộc chúng ghi "chờ SPEC-05 / 06 / 07". Dẫn chứng `file:line` tính trên nhánh `feat/new_engine_ui`; đường dẫn tương đối gốc repo; "chưa kiểm" = chưa đọc code để xác nhận. Số đếm lấy từ lệnh chạy ngày 09/12/2026.

## 0. Tóm tắt quyết định

| # | Quyết định | Lý do |
|---|---|---|
| T1 | Test UI chỉ chạy trên máy (C16); CI chỉ build + `cargo test` không UI (đúng như `.github/workflows/test.yml:35-37` hôm nay) | Chủ nhân chốt; GUI test cần desktop thật |
| T2 | 8 lớp L0 đến L7 theo PLAN mục 7, mỗi lớp có thư mục, tên, lệnh, mục tiêu thời gian riêng (mục 2) | Lớp thấp nhanh và nhiều, lớp cao chậm và ít |
| T3 | Golden JSON là hợp đồng giữa TS cũ và Rust mới; có `golden.lock` (hash từng module) và log lý do khi đổi (mục 3.4) | Golden đổi lén là cách nhanh nhất để parity mất mà test vẫn xanh |
| T4 | E2E bridge là 1 giao thức JSON qua WebSocket loopback, 1 crate type `e2e-proto`, 2 adapter (GPUI, SwiftUI), 1 runner Node `apps/e2e-native` (mục 4) | Kịch bản viết 1 lần chạy 2 nền tảng; thay `apps/shell/e2e/*.cjs` |
| T5 | Bridge chỉ tồn tại trong build có feature `e2e` (Rust) / điều kiện `ORRERY_E2E` (Swift); release không có; kiểm bằng test nhị phân (mục 4.5) | Bridge có `prefs.set`, `seed`, `type`: lộ ra là mất an toàn |
| T6 | Mọi widget tương tác bắt buộc có test id; build E2E tự kiểm cây không có node tương tác thiếu id | Test id là hợp đồng, không thêm sau |
| T7 | Ảnh so theo nền tảng với baseline của chính nó, không so pixel với web (ảnh web `docs/qa/baseline`, 68 ảnh, chỉ để người xem đối chiếu) (mục 5.3, R2B-18) | DirectWrite và CoreText khác nhau (`SPEC-03` mục 5.3) |
| T8 | Đo C15 bằng 1 script soak, 1 CSV, 1 báo cáo HTML, cùng kịch bản cho Tauri 4.1.x, Windows, macOS (mục 6) | Số so được với nhau |
| T9 | `npm run qa` đọc bảng map `scripts/qa-native-map.json` (dữ liệu, không code) để chọn crate test, Swift test, nhóm E2E native (mục 9) | Thêm feature thì thêm 1 dòng JSON |
| T10 | Luật tài nguyên: mọi lệnh test có `-j` / `--jobs` theo `JIN_MAX_THREADS`; soak chạy một mình | Chủ nhân dùng máy song song, max 90% CPU / RAM |
| T11 | C15 có **một định nghĩa** (mục 6.1): 3 số A / B / C; ngân sách nhóm có dòng host và cộng đúng tổng (mục 6.6) | R1 (X7): 3 spec đo 3 kiểu, cổng G5 không chấm được |
| T12 | Mốc E2E 4.1 (WP-09.0) có trước G1; G3 chạy lại bộ CDP cũ trên webview embed; bỏ so pixel với web (mục 5.3) | R1 (X13): "xanh" không có mốc; bounds lệch 2 px không đạt được với titlebar hệ thống (C9) |
| T13 | E2E mặc định dùng event giả qua bridge; phím OS thật (`os:true`) chỉ chạy khi có cờ `--os-input` trong phiên riêng, chỉ chạy theo lịch đêm (C20) | R1 (X16): phím thật chiếm bàn phím và focus của chủ nhân |
| T14 | `node scripts/qa-remote.mjs` (viết lại, chạy host thật, 0 test khớp = FAIL), E2E `remote-host-real` và `mcp-tools-matrix` (25 tool) chạy ở **mọi cổng từ G3** | R1 (X3): remote, MCP, Telegram là dịch vụ always-on, chuyển sang Rust ở P4.0 (SPEC-01 mục 13); R2 (Y8, Y10): bản cũ không chạm host, số tool lệch |
| T15 | Bộ **nhanh** mỗi commit ≤ 10 phút; bộ **đầy đủ** chạy đêm mỗi cổng, 2 đến 3,5 giờ mỗi nền tảng (mục 7.5, 9.3) | R2 (Y15): "toàn bộ < 45 phút" không khớp ~430 kịch bản |
| T16 | Cột "Kiểm bằng" của SPEC-08a / 08b ghi **tên kịch bản** `e2e/<nhóm>/<tên>`; test id phần tử ghi riêng (mục 4.3) | R2 (Y14): 2 file parity dùng 2 loại mã |

## 1. Hiện trạng

### 1.1 Số test từng lớp (lệnh thật)

| Lớp hôm nay | Số đếm | Lệnh đếm |
|---|---|---|
| Vitest `apps/web` | 438 file, **3 538** `it(` / `test(` | `rg --no-config -c -g '*.test.ts' '^\s*(it\|test)(\.each)?\(' apps/web/src` |
| Vitest `apps/pwa` | 298 | cùng mẫu, `apps/pwa` |
| Vitest `apps/relay` | 64 | cùng mẫu, `apps/relay` |
| Vitest `packages/habblaud` (Office, bỏ ở P12) | 532 | cùng mẫu |
| `packages/shared`, `mist-tokens`, `apps/mobile`, `apps/layout-daemon` | 0 test vitest | cùng mẫu |
| Rust `apps/core` | **1 350** `#[test]` / `#[tokio::test]` | `rg --no-config -c --glob '*.rs' '#\[(tokio::)?test' apps/core` |
| Rust `apps/shell` | **787** | cùng mẫu, `apps/shell` (R0 chưa đếm số này) |
| E2E CDP | 132 file `.cjs` trong `apps/shell/e2e` = 129 script + 3 helper (`cdp.cjs`, `run.cjs`, `ui-gen.cjs`); `run.cjs` chạy tuần tự **58** tên (`apps/shell/e2e/run.cjs:8-9`), phần còn lại chạy rời qua `qa-fast` | `ls apps/shell/e2e/*.cjs` |
| Ảnh baseline web | 68 PNG trong `docs/qa/baseline` (scene x theme x width, `scripts/ui-shots.mjs`) | `ls docs/qa/baseline` |

Rust theo crate (`apps/core/crates`): `core-desk` 638, `core-transcript` 98, `core-monitor` 94, `core-http` 80, `core-disk` 75, `core-store` 70, `core-pty` 61, `core-bin` 49, `core-remote-proto` 48, `core-toast` 46, `core-sources` 46, `core-procs` 20, `core-serve` 14, `core-bridge` 11.

Số liệu chuẩn (X26, đã dò 09/12/2026, mọi spec dùng đúng các số này): 129 script E2E `.cjs` (132 file trừ 3 helper; 58 tên trong `run.cjs`); 35 push event `subscribe` trong shim; 25 tool MCP `orrery` (`tools.json`), 38 action `handleOrrery`; 404 kênh `ccm:*`; 395 `.vue`; 10 trang Settings; 22 theme thực + 4 alias (C1 R3: 22 theme thật + 4 tên cũ trỏ về); 190 key prefs `ccm.*`.

Fixture đã có (dùng lại ở mục 3): `core-store/tests/golden/` (2 file), `core-store/tests/replay/` (`monitor.node.trace.json`, `monitor.ops.json`), `core-store/tests/{golden,replay,shared_ts}.rs`, `core-pty/tests/fixtures/pty-control.json`, `core-remote-proto/tests/vectors.json`, `apps/shell/e2e/fixtures/`, `docs/qa/*/` (ảnh theo đợt).

Cơ chế so JSON có sẵn: `same()` ở `apps/core/crates/core-store/tests/golden.rs:11` (số so theo `f64`, báo `dropped` / `added`); `replay.rs:11` có bản riêng cùng ý.

### 1.2 `npm run qa` hôm nay làm gì

`scripts/qa-fast.mjs` (`package.json`: `"qa": "node scripts/qa-fast.mjs"`) đọc `git diff` rồi:
1. `typecheck` các workspace npm bị đổi (`qa-fast.mjs:97-98`, `packages/shared` đổi thì typecheck hết).
2. `vitest related --run --passWithNoTests --retry=1` trên file đổi (`:161`).
3. `cargo test -j <threads> -p <crate>` cho crate trong `apps/core/crates/<c>/` có `.rs`, `Cargo.toml`, `.json` đổi (`:104-108`, `:163`), và `cargo test` của `apps/shell` nếu shell đổi (`:164`).
4. E2E map: 53 dòng regex file đổi sang tên script (`E2E_MAP` bắt đầu `:26`), chạy song song `--jobs` (mặc định 3); tự `vite build` + `cargo build shell` khi cần (`:121`, `:167`).
5. Cờ: `--dry --no-e2e --no-cargo --e2e=a,b --base=<ref> --jobs=<n> --all-e2e-map --shots`.

Script khác: `scripts/qa-remote.mjs` (cổng điện thoại, giữ nguyên), `scripts/ui-shots.mjs` (chụp scene web bằng dữ liệu giả + so baseline, `scripts/ui-shots/README.md`), `scripts/demo-fixture.mjs` (sinh session giả, có `--seed` và `--record`, `demo-fixture.mjs:17-19`), `scripts/measure.mjs` (đo bundle web + thời gian mount; chạy Electron cũ, `measure.mjs:3`).

Lỗ hổng đo hiệu năng: `docs/perf/README.md` mô tả `scripts/perf-bench.mjs` nhưng **file không có trong repo** (`ls scripts/perf-bench.mjs` báo không tồn tại; chỉ còn JSON kết quả `docs/perf/*.json`). Phải viết lại (WP-09.8a).

### 1.3 E2E CDP hôm nay phủ luồng nào

`apps/shell/e2e/cdp.cjs` mở Tauri shell, nối CDP (`launch`, `evaluate`, `shot`, `type`, `key`, `waitFor`, `cdp.cjs:147,200`). Trên Windows CDP là của WebView2; trên macOS dùng CDP giả `apps/shell/src/e2e_cdp.rs` (492 dòng, bật bằng `CCM_E2E_CDP_PORT`, `e2e_cdp.rs:40`). Biến môi trường: `docs/env.md:48`.

Phân nhóm theo tên file (chưa đọc nội dung từng file; phần "chưa kiểm" ở bảng 4.8):

| Nhóm | Script (rút gọn) | Số |
|---|---|---|
| Khung, cửa sổ, first run, theme | `window-restore desktop-only csp whats-new v112b-first-run v112c-empty v110-external-open v111q-launch-argv v90-bug-report v91-themes v109-themes-all` | 11 |
| Monitor, rail, inbox, toast, menu | `rail rail-peek rail-reorder sidebar v103-rail v104-inbox v104-clash v111-rail-filter v109-project-menu v50-groups v100-menu-bar v100-menu-click v100-menu-queue v100-menu-toast v109-notify wp112e-notify v80-toasts v89-pane v89-session-tools v52-polish v102-next v109-shell-done v109-footer-sys v112-header` | 24 |
| Workspace, terminal | `split pane-drag tabs-cwd term-ime v109-term-search v112-cmdhist v112d-launch-template v111q-overview v118-stage project-panes core-pty v109-shortcuts v114-prompts` | 14 |
| Files, editor | `explorer explorer-menu file-editor minimap links v103-explorer v111-send-selection v67-ide v69-ide drawable-preview v111-preview flutter-preview` | 12 |
| Git | `diff split-diff log v103-log-diff v111-pr v111-wt v111-checklist v112-stash v109-diff-comments v109-secret-guard github-accounts v104-turn-changes` | 12 |
| Agent tools, chat, MCP | `v51-compact v70-tools v80-mcp agent-api v109-chat-view v111-commit-chat v111-export v109-share-mode v111-pick browser v104-deepseek-lazy extensions` | 12 |
| Run, Devices | `run-pane run devices v97-device` | 4 |
| Remote, push | `v97-remote v98-remote-next v113-connect push` | 4 |
| Disk | `v101-apps-ram v101-diskclean-system v101-diskclean v101-diskmap-fast v101-diskmap-host v101-diskmap-ui v101-dupes v101-mcp-disk v101-organize v101-projsize v101-qa v101-sdk-move v101-snap` | 13 |
| Office, Map, ảnh minh hoạ | `agent-map v79-shots v80-shots readme-shots` | 4 |
| Chưa phân loại (chưa đọc nội dung) | `p2 p3 p4 p5 p6 t1 tier2 v25 v27 v49-open v72 v73 v76 v77b v78 loose-kit layout-speed shell-agent ui-gen pane-probe` | 21 |

`run.cjs:7` có `CLASSIC_ONLY` = `v25 tier2 extensions push split-diff v70-tools`: chạy riêng cho giao diện classic.

### 1.4 Cái gì mất khi bỏ webview

| Mất | Hậu quả | Bù bằng |
|---|---|---|
| DOM + selector + `evaluate(js)`: đọc mọi state, gọi mọi store | Test cũ dựa `document.querySelector`, `__vue_app__`, `data-testid` | Cây phần tử + test id qua bridge (mục 4); `metrics`, `terminal.text` thay `evaluate` |
| Playwright / `ui-shots` chụp scene Vue bằng dữ liệu giả, không cần core | Mất chế độ xem UI không cần app thật | Chế độ `seed fixture` + scene native (mục 5.3) |
| CDP Profiler, trace Chromium (`docs/perf/README.md`) | Mất profile theo hàm | `samply` (Windows), Instruments Time Profiler (mac), `metrics` của bridge |
| `vitest` + `happy-dom` chạy component | 3 538 case đa số là logic thuần + store; phần component mất | Logic thuần sang `cargo test` qua golden (mục 3); component sang L3 |
| E2E 1 bộ cho 2 OS (CDP giả trên mac) | 2 UI khác nhau cần 2 adapter | Bridge chung + runner chung |
| `ui-shots` so ảnh web với baseline | Baseline web chỉ còn ý nghĩa giai đoạn parity | Mục 5 |

Ước lượng phần vitest chuyển được: bảng D4 của SPEC-02 nêu khoảng 520 test nguồn cho golden (mục 3.2); phần còn lại trong 3 538 là UI Vue sẽ bị gỡ cùng `apps/web` ở P12 (trừ phần webview giữ lâu dài).

## 2. Kim tự tháp 8 lớp

Thời gian mục tiêu tính trên máy dev của chủ nhân, `-j 4`, build đã ấm. Cột "ai viết": gói việc WP theo mục 10 hoặc SPEC khác.

| Lớp | Phạm vi | Công cụ | Vị trí file | Đặt tên | Ai viết | Chạy khi | Mục tiêu |
|---|---|---|---|---|---|---|---|
| L0 Rust unit | `host-core`, `ui-api`, `core-vm`, `term-core`, mọi `core-*`; `layer-rules` | `cargo test --locked -j 4` | `apps/core/crates/<c>/src/**` (`#[cfg(test)]`) và `<c>/tests/*.rs` | `fn <đơn_vị>_<tình_huống>_<kỳ_vọng>`; file theo chủ đề (`viewers.rs`, `flow.rs`) | WP của crate đó (SPEC-01, 02, 03) | mỗi lần lưu (qa), mọi cổng | crate đơn: < 20 s; cả `apps/core`: 4 đến 8 phút (sau khi `host-core` nhận `remote/`, 393 test, `core-disk`, golden) |
| L1 Golden | logic TS đã port (reducer, diff, graph, fuzzy, palette, menu, split, usage, recap, theme, i18n) | vitest (ghi / kiểm) + `cargo test -p core-vm --test golden` | `apps/web/src/golden/*.golden.test.ts`, `apps/core/crates/core-vm/tests/golden/<module>/*.json`, `term-core/tests/fixtures` | `<module>/<case>.json`, case kebab-case mô tả tình huống | WP-02.x, 03.x (cùng người port module) | đổi TS hoặc Rust của module; G2 | `cargo test -p core-vm --test golden` < 15 s |
| L2 Hợp đồng | `ui-api` khớp type TS; kênh `ccm:*` đủ; ts-rs sạch | `cargo test -p ui-api`, `git diff --exit-code packages/shared/src/gen` | `ui-api/tests/{inventory,contract}.rs`, `ui-api/tests/contract/<channel>.json` | `<channel>.json` (vd `git-status.json`) | WP-02.x theo domain | đổi `ui-api`, `packages/shared`; G1, G2 | < 30 s |
| L3 View model, view | model Swift, view GPUI, Kit widget | XCTest; `#[gpui::test]` + `TestAppContext` | mac: `apps/mac/Tests/Feature<X>Tests/<Feature>Tests.swift`; win: `apps/win/src/<feature>/tests.rs` hoặc `apps/win/tests/<feature>.rs` | Swift `test<Hành_vi>`; Rust `view_<widget>_<case>` | nửa Win / nửa mac của mỗi WP feature | đổi file app; G3 đến G11 | Win < 60 s, mac < 90 s |
| L4 Snapshot | từng màn x theme x locale | swift-snapshot-testing (mac); bridge + `ui-compare.py` (Win) | mac: `apps/mac/Tests/OrreryUITests/__Snapshots__/`; win: `apps/win/tests/shots/baseline/` | `<scene>--<theme>--<locale>--<width>.png` (giống `ui-shots`) | nửa nền tảng của WP feature; scene chung do WP-09.7 | cổng feature; đổi widget / token | 1 theme x 1 locale: < 3 phút / nền tảng |
| L5 E2E | luồng user trên app thật (chế độ sandbox) | bridge + runner Node | `apps/e2e-native/scenarios/<nhóm>/<id>.e2e.mjs` | `<nhóm>-<luồng>.e2e.mjs` (vd `monitor-rail-filter.e2e.mjs`) | WP-09.x (khung) và WP feature (kịch bản nhóm mình) | cổng feature; trước release | mỗi kịch bản 30 đến 45 s gồm mở app, nhóm < 10 phút; toàn bộ (~430 kịch bản) 2 đến 3,5 giờ / nền tảng ở `--jobs 2`, chạy đêm (mục 7.5); bộ nhanh mỗi commit chỉ ~20 kịch bản smoke (mục 9.3) |
| L6 Hiệu năng | RAM, CPU ẩn, gõ, throughput, mở app, soak | `apps/e2e-native/perf/*.mjs` + sampler OS | `apps/e2e-native/perf/`, kết quả `docs/perf/native/<nhãn>-<os>.csv` | `<kịch-bản>-<os>-<nhãn>` | WP-09.8a, 09.8b, 09.9 | G0 (baseline), G3, mỗi cổng, G5, G12 | smoke 5 phút; soak 8 giờ |
| L7 QA tay | checklist nhóm, dogfood Preview, QA IME / a11y | `jin-qa` + chủ nhân | `.planning/native-ui/qa/<nhóm>.md` | `QA-<NHÓM>-<nn>` | WP feature viết checklist; chủ nhân chạy | cổng feature, hằng ngày với Preview | 30 phút / nhóm |

Quy tắc chung mọi lớp:
- Không comment trong code test (rule của chủ nhân); "tại sao" ghi vào `.code_index/` hoặc `bug_pool/`.
- Test không chạm dữ liệu thật: data dir tạm, `CCM_PORT=0`, `CLAUDE_CONFIG_DIR` / `CODEX_HOME` tạm (giống `docs/perf/README.md` mục Run).
- Test không phụ thuộc mạng; thời gian đo dùng đồng hồ monotonic.
- Mỗi bug đã sửa thêm 1 test ở lớp thấp nhất tái hiện được (đường dẫn vào `bug_pool/` ghi tên test).
- L1 và L2 có "ratchet": số case, số kênh `Typed` chỉ tăng, ghi trong file `.lock`, test fail khi giảm.
- E2E mặc định dùng event giả qua bridge, không giành bàn phím và focus của chủ nhân (mục 4.4a).
- Sandbox đổi cả `HOME` / `USERPROFILE` (không chỉ `CLAUDE_CONFIG_DIR`, `CODEX_HOME`): `apps/shell/src/pty.rs:295-300` chỉ cho `CORE_ENV_KEYS` qua nên shell trong pane vẫn chạy với HOME thật nếu không đặt; test sandbox so mtime thư mục home trước / sau, không file nào ngoài thư mục tạm bị ghi (R1B-27).
- Luật "không cuộn ngang" (CLAUDE.md hard rule) có kịch bản `no-hscroll` ở mọi cổng feature: offset cuộn ngang = 0 ở mọi view và mọi cỡ cửa sổ tối thiểu; quy tắc Kit: chữ dài cắt ellipsis hoặc xuống dòng (R1A-29).

### 2.1 Fake và fixture dùng chung

| Thành phần | Vai trò | Nguồn |
|---|---|---|
| `FakeUi`, `FakeWorkspace` | Thay `HostUi`, `WorkspaceHost`; ghi lời gọi, trả lời theo kịch bản | `host_core::testing`, SPEC-00 mục 5 (dòng 275), SPEC-01 WP-01.13 |
| `Sandbox` (Rust + Node) | Tạo data dir, config dir, port tạm; dọn khi xong | `apps/core/crates/host-core/src/testing.rs`, `apps/e2e-native/lib/sandbox.mjs` (mới) |
| `demo-fixture.mjs` | Session / subagent giả từ transcript tổng hợp, `--seed`, `--record` | `scripts/demo-fixture.mjs` |
| `term-record` + `fixtures/bytes` | 30 case byte PTY | SPEC-03 mục 2.8, 5.1 |
| `stub` process của `core-pty` | PTY server giả cho test client | `core-pty/tests/stub.rs` |

## 3. Golden vector

### 3.1 Cơ chế (lấy từ SPEC-02 mục D)

Giữ nguyên SPEC-02 D1 đến D3: `apps/web/src/golden/*.golden.test.ts` ghi / kiểm; JSON ở `apps/core/crates/core-vm/tests/golden/<module>/<case>.json` định dạng `orrery-golden/1`; `apps/core/crates/core-vm/tests/golden.rs` đọc hết và gọi bảng `module/fn -> closure`; `scripts/golden-export.mjs` chạy vitest với `ORRERY_GOLDEN=write`. Bổ sung của spec này:

1. `golden.rs` fail nếu thư mục có JSON mà không có closure (case mồ côi) hoặc ngược lại.
2. Mỗi case có trường `source` (`file:dòng` của test vitest gốc); test `golden_sources` kiểm file đó còn tồn tại, trừ sau P12 (mục 3.5).
3. `float` mặc định 1e-9; riêng `theme` cho lệch ±1 mỗi kênh hex (SPEC-04 mục 1.6, dòng 157).
4. Case có trạng thái dùng `steps` (reducer, workspace) và ghi ra state sau từng bước để lệch chỉ ra bước nào.
5. Chạy song song: `golden.rs` dùng 1 test mỗi module (`#[test] fn golden_<module>`) để báo lỗi tách module.
6. **Ghi golden bằng spy trên chính test gốc (X14, thay cách "chép input")**: setup `ORRERY_GOLDEN=write` bọc export của module bằng `vi.spyOn`, ghi cặp (input, output) lúc test cũ chạy; không chép tay input từ test. `golden_sources` lưu thêm hash thân hàm `it(...)` gốc, lệch thì báo; case `source: handwritten` (mục 8a) không có hash.
7. **Mỗi case có `env {tz, now, locale}`** (R2B-11, Y13): hàm đọc giờ nhận `now` + offset tiêm vào, không đọc đồng hồ máy; mọi case cố định TZ, `now`, locale. Case có `env.tz` được so với chính TZ đó. Chỉ module đánh dấu `tz_free` (không đọc múi giờ) mới chạy 2 lần `TZ=Asia/Ho_Chi_Minh` và `TZ=America/Los_Angeles` và đòi kết quả trùng; module theo ngày (`usage`, `recap`, `away`, break reminder) khai `env.tz` và không đòi trùng giữa 2 TZ.
8. **2 tầng so**: `asserted` (trường mà `expect` của test gốc kiểm) bắt buộc khớp, là cổng; `observed` (phần còn lại) chỉ tham khảo, không làm cổng, khớp hoặc ghi `known_diff` có lý do. Cơ chế lấy `asserted` bằng proxy trong `expect` chưa chứng minh: WP-02.6 chạy spike 1 ngày trên 3 module (`commitGraph`, `usage`, `sessionSort`) đo tỉ lệ trường asserted bắt đúng; không đạt thì `asserted` khai tay theo từng `it` trong `targets.ts`.
8a. **Module không có test gốc** (Y13, R2B-11c): vitest viết trước trên code TS (vẫn chạy được), rồi spy như thường; nếu không thể thì case viết tay theo hành vi web, review như code, đánh dấu `source: handwritten` trong JSON. `golden_sources` bỏ qua kiểm file cho case `handwritten` nhưng đếm riêng: báo cáo G2 in số case `handwritten` trên tổng, ratchet không cho tăng khi không có dòng `CHANGES.tsv`.
9. Bộ case collation tiếng Việt + số cho mọi chỗ sort (`a2 < a10`, `Đ` và `D`, NFC và NFD, hoa thường); crate collation chốt ở WP-02.8 (dẫn chứng chỗ dùng `localeCompare`: `features/monitor/lib/sessionSort.ts:28,32`, `features/rail/lib/projectGroups.ts:38`, `core/lib/fuzzy.ts:118`).

### 3.2 Phạm vi và cổng

| Module `core-vm` | Case tối thiểu để qua cổng | Cổng |
|---|---|---|
| `entities`, `client` (reducer monitor) | các test `connection.batch`, `stores`, `peers`, `toolSpans` (SPEC-02 D4: 24 + 8 + 12 + 5) + replay | G2 |
| `derive::{groups,header,rail,inbox,usage,recap}` | `rail` 50 + `railLive` 16 + `railPeek` 27 + `railMode` 11, `sessionGroups` 5, `headerStatus` 13, `inbox` 7, `usage` 21, `recap` 4, `toolTimeline` 8 | G2 (dùng ở G4, G11) |
| `workspace` | `splitLayout` 24, `layout` 19, `layoutUndo` 7, `layoutPresets` 14, phần thuần `workspace.test.ts` | G2 (dùng ở G5) |
| `search`, `diff`, `graph` | `paletteSearch` 21 + case tiếng Việt NFD; `diffBlocks` 13, `splitDiff` 15, `commitGraph` 7, thêm 10 diff thật | G2 |
| `theme`, `i18n` | `customTheme`, `mau` (seed cố định + 100 seed ngẫu nhiên); mọi khoá có `{` hoặc `\|` x 2 locale; mọi tập theme (22 theme thực + 4 alias) | G2 |
| `term-core` (menu, marks, links, problems) | 41 fixture click-menu + 10 `.bin`; golden `shellMarks`, `fileLinks`, `terminalProblems` | G2 |

Tổng nguồn vitest khoảng 520 case (SPEC-02 D4); đã tính thêm case NFD và diff thật thì mục tiêu G2 là **không dưới 560 file JSON case** (chốt lại sau WP-02.x đầu tiên).

### 3.3 Fixture terminal dùng chung 2 renderer

Cấu trúc theo SPEC-03 mục 2.8 và 5:

```
apps/core/crates/term-core/tests/fixtures/
  bytes/<case>.bin
  bytes/<case>.json
  expect/<case>/{screen.txt,grid.json,menu.json,marks.json,links.json,problems.json,snapshot.txt}
  ui/<case>.json
```

| Test | Chạy ở | Lệnh | So với |
|---|---|---|---|
| Phân tích (menu, marks, links, problems, snapshot) | Rust thuần, 2 OS | `cargo test -p term-core -j 4` | `expect/<case>/*.json` |
| Grid parity Windows | app Win qua bridge `terminal.grid` | `node apps/e2e-native/perf/term-parity.mjs --platform win` | `expect/<case>/grid.json` (sinh từ `alacritty_terminal` headless) |
| Grid parity mac | app mac qua bridge `terminal.grid` (buffer SwiftTerm) | `... --platform mac` | cùng `grid.json`, trừ danh sách 5.3 SPEC-03 |
| Ảnh terminal | mỗi nền tảng so ảnh của chính nó | mục 5 | `baseline/terminal/<case>--<theme>.png`, ngưỡng 0,5% (SPEC-03 mục 5.2) |

`term-parity.mjs` nạp `bytes/<case>.bin` qua lệnh bridge `terminal.feed {paneId, base64, steps}` (chế độ `fixture`: pane không có PTY thật, byte vào thẳng model; chỉ có trong build `e2e`), gọi `terminal.grid`, rồi so từng cell. Danh sách bỏ qua (5.3 SPEC-03) nằm ở `expect/<case>/tolerance.json` để người duyệt thấy.

### 3.4 Cập nhật golden có kiểm soát

Golden đổi hợp lệ khi hành vi đổi có chủ ý. Quy trình:

1. Sửa code, chạy `cargo test -p core-vm --test golden` ra lệch.
2. `node scripts/golden-export.mjs --module <m> --diff` in từng case lệch (trường, giá trị cũ, giá trị mới), chưa ghi.
3. `node scripts/golden-export.mjs --accept <m> --reason "<lý do một câu>"` mới ghi: cập nhật JSON, cập nhật hash module trong `core-vm/tests/golden/golden.lock`, nối 1 dòng vào `core-vm/tests/golden/CHANGES.tsv` (`ngày  module  hash cũ  hash mới  số case đổi  lý do`).
4. Test `golden_lock` fail nếu hash thực tế khác `golden.lock` (đổi JSON bằng tay).
5. Review: diff `CHANGES.tsv` là thứ đọc đầu tiên; thêm case không cần `--reason`, sửa hoặc xoá case cần.
6. Ngoại lệ "TS lệch Rust vì Rust đúng hơn" (ví dụ bug đã có trong TS): ghi `known_diff: true` trong case + dòng vào `.code_index`; golden lấy theo Rust, vitest check bỏ qua case đó.

### 3.5 Golden sau P12

Khi gỡ `apps/web`, JSON trở thành nguồn duy nhất. `golden-export.mjs` đổi thành `cargo run -p core-vm --bin golden-bless -- --module <m> --reason ...` ghi từ output Rust hiện tại; vẫn qua `golden.lock` và `CHANGES.tsv`. WP-09.2 viết sẵn cả 2 đường để P12 chỉ đổi cờ.

### 3.6 Fixture monitor

| Fixture | Nguồn | Dùng ở |
|---|---|---|
| `core-store/tests/golden/*.json`, `replay/*` | có sẵn (`golden.rs`, `replay.rs`) | giữ nguyên; `core-vm` replay chạy cùng trace |
| Trace mới cho `core-vm` | `node scripts/demo-fixture.mjs --sessions=6 --subagents=3 --seed=<n> --record=<file>` rồi chạy qua `StoreTap` | `core-vm/tests/replay.rs`: sau mỗi N event, state `core-vm` phải khớp state sinh từ reducer TS (golden `steps`) |
| `monitor-fixture.json`, `demo-30x6.json` | `docs/qa/v118/` (đã có) | scene native + snapshot mục 5.3 |
| Fixture từ dữ liệu thật của chủ nhân (C30) | chỉ giữ trên máy, không đưa vào repo | test đọc qua đường dẫn ngoài repo (biến môi trường), thiếu thì skip có lý do |
| Trace tải nặng | `--sessions=30 --subagents=6 --tick=250` (số đo audit: 760 đến 810 event/s, `.planning/AUDIT-2026-10-15-performance.md:27`) | G2 bench `core-vm`, spike S6 |

Điều kiện `--seed`: cùng seed thì cùng trace (`demo-fixture.mjs:17-19`, thời gian logic cố định); WP-09.2 thêm test Node kiểm 2 lần chạy cùng seed ra cùng file.

## 4. E2E bridge

### 4.1 Kiến trúc

```
apps/e2e-native/ (Node)  --WS JSON-->  app (feature e2e)  :  adapter GPUI | adapter SwiftUI
  run.mjs, lib/client.mjs                      |
  scenarios/<nhóm>/*.e2e.mjs                   +-- crate e2e-proto (type, validate, schema JSON)
  perf/*.mjs, adapters/tauri-cdp.mjs
```

- Crate mới `apps/core/crates/e2e-proto` (thuần, `publish = false`): enum `Cmd`, `Reply`, `NodeInfo`, mã lỗi; sinh `schema.json` dùng cho runner Node và cho Swift (viết tay tương ứng, test so schema).
- Server WS dùng chung 1 cài đặt Rust trong crate `apps/core/crates/e2e-host` (cargo feature `e2e`, KHÔNG đặt trong `host-core` để bản release không kéo theo; R1A-10, R1B-26): bind loopback, kiểm token, sandbox, một client, `secretMask`. Hai nền tảng chỉ cài adapter UI.
- Adapter GPUI `apps/win/src/e2e/` (cargo feature `e2e`): registry node, thực thi lệnh trên main thread GPUI.
- **Tên cấu hình build (R2A-26, Y11, nguồn duy nhất, SPEC-05 / 06 trỏ về đây)**: Windows `cargo build --profile qa --features e2e` (`[profile.qa]` = release + `debug-assertions = off`, có feature `e2e`); macOS cấu hình `QA` (= Release + cờ `ORRERY_E2E`, bundle id `dev.ccm.orrery.shell`). Mọi chỗ ghi "build `e2e`", "cấu hình E2E", "build `qa`" đều là cấu hình `QA` này (hoặc `Debug` + `e2e`); không có cấu hình thứ ba.
- Adapter SwiftUI `apps/mac/Sources/E2EBridge/` (chỉ có trong cấu hình `QA` và `Debug`, theo SPEC-06 mục 1.2): duyệt cây accessibility, thực thi trên `@MainActor`, gọi `e2e-host` qua FFI. SPEC-06 06.16 phải khớp (server không viết lại bằng `Network.framework`, không nằm trong `host-core::e2e`).
- `apps/e2e-native/adapters/tauri-cdp.mjs`: cài subset lệnh trên CDP của bản Tauri 4.1.x để chạy kịch bản perf baseline (mục 6.5) và, trong giai đoạn parity, chạy cùng kịch bản trên cả web.

### 4.2 Giao thức

Truyền tải: WebSocket `ws://127.0.0.1:<port>/e2e`, subprotocol `orrery.e2e.<token>`; mỗi frame text là 1 JSON.

```json
{"id":12,"cmd":"click","args":{"id":"rail.row.s-42"}}
{"id":12,"ok":true,"result":{"hit":{"x":412,"y":188}}}
{"id":13,"cmd":"find","args":{"role":"button","text":"Mở"}}
{"id":13,"ok":false,"error":{"code":"not_found","message":"no node","timeoutMs":0}}
{"event":"frame","seq":881,"t":123456789}
```

`id` do client đặt, duy nhất theo kết nối. Lỗi có mã cố định: `not_found`, `ambiguous`, `timeout`, `disabled`, `offscreen`, `bad_args`, `forbidden`, `unsupported`.

| Lệnh | Tham số | Kết quả | Ghi chú |
|---|---|---|---|
| `hello` | `{client, proto}` | `{app, version, os, build, proto, dataDir, sandbox:true}` | từ chối nếu `sandbox` sai (mục 4.5) |
| `tree` | `{root?, depth?, visible?}` | cây `NodeInfo` | `NodeInfo = {id, role, label, value, bounds:{x,y,w,h}, enabled, focused, visible, children}` |
| `find` | `{id? , role?, text?, within?, all?}` | 1 node hoặc mảng | `text` so khớp `label` / `value` đã dịch (kiểm i18n); mặc định lỗi `ambiguous` nếu > 1 và không `all` |
| `click` | `{id \| node, button?, count?, mods?}` | `{hit}` | cuộn vào vùng nhìn trước; `disabled` / `offscreen` là lỗi |
| `type` | `{text, id?}` | `{}` | chèn văn bản như IME commit (không giả phím) |
| `key` | `{combo, id?, os?}` | `{}` | `combo` kiểu `Ctrl+K`, `Cmd+Shift+P`, `Alt+ArrowLeft`; mặc định đi qua đường event giả nội bộ (X16); `os:true` (SendInput / CGEvent thật, cần cửa sổ foreground) bị từ chối `forbidden` trừ khi runner chạy với `--os-input` (mục 4.4a) |
| `scroll` | `{id, dx, dy, to?}` | `{offset}` | `to: "end" \| "start" \| rowId` |
| `text` | `{id}` | chuỗi | text hiển thị của node; terminal dùng `terminal.text` |
| `screenshot` | `{target:"window"\|"element", id?, scale?, name}` | `{path, w, h}` | ghi vào `ORRERY_E2E_OUT`, không trả base64 (giữ frame nhỏ) |
| `waitFor` | `{cond, timeoutMs}` | `{elapsedMs}` | `cond`: `{id, visible\|hidden\|enabled\|text:"..."\|count:n}` hoặc `{idle:ms}` (không frame mới trong `ms`) hoặc `{metric, op, value}`; thay vòng `sleep` |
| `metrics` | `{window?:ms}` | `{rssPrivate, cpu, frames:{n,p50,p95,p99,max}, threads, handles}` | `rssPrivate` bytes theo mục 6.2; `cpu` là phần trăm 1 nhân trong khoảng `window` |
| `prefs.get` / `prefs.set` | `{key}` / `{key,value}` | giá trị | qua `core-prefs`; chỉ trong sandbox |
| `seed` | `{fixture, args}` | `{sessions, panes}` | nạp fixture (mục 4.6): `monitor`, `workspace`, `prefs`, `git-repo`, `files`, `telegram`, `phone` |
| `window` | `{op:"hide"\|"show"\|"minimize"\|"resize", w?, h?}` | `{}` | phục vụ soak ẩn cửa sổ |
| `terminal.text` | `{paneId, from?, to?}` | các hàng | đọc model `term-core`, không phụ thuộc renderer |
| `terminal.grid` | `{paneId}` | từng cell | cho parity (mục 3.3) |
| `terminal.feed` | `{paneId, base64, steps?}` | `{}` | chỉ pane `fixture` |
| `latency.key` | `{paneId, text, n}` | `{samples:[ms], p50, p95, p99}` | mục 6.3 |
| `app` | `{op:"quit"\|"restart"\|"crash"\|"lag"\|"evict"\|"clock", where?:"ui"\|"host-thread"\|"ffi", ms?}` | `{}` | `evict` giả điều kiện "cửa sổ ẩn đủ lâu" (pool webview, hẹn giờ ẩn) và `clock {ms}` đẩy đồng hồ giả của host cho các hẹn giờ (nhắc nghỉ, away, toast) để kịch bản không chờ thật 10 phút (Y15, R2B-06); chỉ build QA. `crash {where}` làm app chết thật; test kiểm PTY đóng cùng app (chốt C10/C22): `orrery-core` thấy stdin EOF thì đóng mọi PTY như hôm nay (`apps/core/crates/core-pty/src/server.rs:47-64`, job object `KILL_ON_JOB_CLOSE` ở `core-pty/src/jobs/windows.rs:36`), không còn process mồ côi; mở lại app khôi phục pane bằng `--resume`. `lag` tiêm `RecvError::Lagged(n)` vào tap monitor, chỉ build `e2e` |
| `ime.replay` | `{id\|paneId, script}` | `{}` | phát lại chuỗi phím Unikey / EVKey đã ghi (Win: `VK_BACK` + `KEYEVENTF_UNICODE`; mac: `setMarkedText` / `insertText` theo kịch bản Telex); chạy trên terminal, Input Kit, editor, ô tìm palette; chỉ nền tảng cài được, còn lại `unsupported` (R1B-16) |
| `vm` | `{slice}` | JSON | dump slice `core-vm` (đối chiếu golden, kiểm 1 nguồn trạng thái); đi qua `secretMask`; cả 2 nền tảng (Y11, SPEC-05 mục 4.9, SPEC-06 mục 8) |
| `menu` | `{path}` | `{}` | mac: duyệt `NSApp.mainMenu`, `performActionForItem` theo đường dẫn menu; Windows trả `unsupported` (không có menu bar, C10) |
| `status-item` | `{op:"read"\|"click", id?}` | `{title, items, badge}` | Windows: đọc `TrayModel` hiện tại, bấm mục theo id; mac: đọc tiêu đề, menu, badge của `NSStatusItem`, bấm mục; dùng cho badge / tray waiting (D2, D3) |
| `answer` | `{dialog, value}` | `{}` | trả lời trước hộp `confirm` / chọn thư mục của `HostUi` (cùng cơ chế `CCM_E2E_CONFIRM`, `CCM_E2E_PICK`, nhưng theo từng hộp, không theo biến môi trường toàn cục) |
| `notify-log` | `{since?}` | mảng `{kind, title, masked}` | đọc log notification OS và toast đã phát (log `CCM_E2E_MENU_TOAST_LOG` của Rust, mở rộng cho D1, D4, D5), nội dung qua `secretMask`; cả 2 nền tảng |
| `toast-reply` | `{id, text, op?:"send"\|"close-pane"}` | `{accepted, paneId?, reason?}` | giả lập chủ nhân gõ chữ vào ô trên toast rồi bấm gửi (ngoại lệ 10, C6): `accepted:true` khi chữ + Enter vào đúng pane; pane đã đóng thì `accepted:false, reason:"pane-closed"`, không gõ vào pane khác; chữ không ghi vào `notify-log`; chỉ build `e2e`, cả 2 nền tảng |
| `app` op `open-link` | `{op:"open-link", url}` | `{}` | thêm 16/12 (E2E-OPS): adapter xử lý như deep link từ OS; chỉ scheme `agent-monitor://` / `orrery://`, max 2048 ký tự, không ký tự điều khiển; lỗi `bad_args`, `unsupported`; đọc frame thô qua `e2e_proto::app_ext`, không thêm field vào `Cmd::App` |
| `app` op `second-instance` | `{op:"second-instance", args?: string[]}` | `{exited:true, code:0}` | thêm 16/12: tiến trình thứ hai chuyển args cho instance chính rồi thoát; max 32 phần tử, mỗi phần tử max 1024 ký tự, không NUL; lỗi `bad_args`, `unsupported` |
| `mcp` | `{tool, args?}` | reply tool MCP `{ok, ...}` | thêm 16/12, lệnh thứ 28: `tool` = `[A-Za-z0-9._-]{1,64}`; result qua `secretMask`; `send_to_session` / `open_session submit:true` vào pane agent cần `--agent-input` (gate `targets_agent_pane`, adapter cài `ops()` phải override cho `Cmd::Mcp`), không thì `forbidden`; lỗi `bad_args`, `unsupported`, `timeout` |
| `seed` fixture `telegram` | `{api, token, pairedChatId}` | `{}` | thêm 16/12: app gọi Bot API giả tại `api` thay `api.telegram.org`; `api` bắt buộc `http://` loopback, không `user@`; `token` `[A-Za-z0-9._-]{1,128}`; lỗi `bad_args`, `unsupported` |
| `seed` fixture `phone` | `{role?: "view"\|"chat"\|"full"}` | `{relayUrl, token}` | thêm 16/12: `relayUrl` phải loopback, host kiểm, sai thì `forbidden`; lỗi `bad_args`, `unsupported` |
| `seed` fixture `workspace` | `{waiting?, panes?: 1..16, menu?, addPane?}` | `{panes:[paneId]}` | thêm 16/12: `waiting:true` đưa pane vào trạng thái chờ trả lời, `menu` (`[A-Za-z0-9._-]{1,32}`, vd `permission`) dựng menu click, `addPane` thêm 1 pane; lỗi `bad_args`, `unsupported`. `PROTO_VERSION` giữ 1 (chỉ thêm lệnh) |

Lệnh mới thêm theo nguyên tắc: chỉ khi 2 nền tảng cùng cài được; lệnh không cài thì trả `unsupported` (runner đánh dấu skip có lý do, không bỏ im lặng).

### 4.3 Quy ước test id

Dạng `<feature>.<phần-tử>[.<khoá>]`, chữ thường, `-` trong tên, `.` giữa các tầng, khoá là id thực thể (không phải chỉ số hàng).

| Ví dụ | Ý nghĩa |
|---|---|
| `monitor.board`, `monitor.card.<sessionId>`, `monitor.card.<sessionId>.menu` | bảng, thẻ, menu của thẻ |
| `rail.row.<sessionId>`, `rail.filter.input`, `rail.filter.clear` | hàng rail, ô lọc |
| `workspace.tab.<tabId>`, `workspace.pane.<paneId>`, `workspace.pane.<paneId>.term` | tab, pane, terminal |
| `dialog.<tên>`, `dialog.<tên>.confirm`, `dialog.<tên>.cancel` | hộp thoại |
| `settings.page.<tên>`, `settings.field.<khoá-pref>` | trang, ô theo khoá pref |
| `toast.<id>`, `toast.<id>.action` | toast |

**Hai loại mã, không lẫn (Y14, R2B-09)**: (1) **test id** của phần tử (dạng `.` ở bảng trên) nằm trong cột "Widget" hoặc ghi chú của SPEC-08a / 08b; (2) **tên kịch bản E2E** ghi ở cột "Kiểm bằng" là `E:<nhóm>-<tên>` = `meta.id` của kịch bản, ứng với file `apps/e2e-native/scenarios/<nhóm>/<tên>.e2e.mjs`, tức tên đầy đủ `e2e/<nhóm>/<tên>` (ví dụ `E:monitor-rail-filter` là `e2e/monitor/rail-filter`; nhóm là 1 từ, cắt ở dấu `-` đầu tiên). Mã dạng `agent.turn-review.open` trong cột "Kiểm bằng" là sai loại, `e2e-coverage.mjs` (WP-09.11) fail. Bảng ánh xạ mã cũ của 08b sang tên kịch bản do WP-09.11 sinh, kèm số chỗ thay.

`role` lấy từ tập đóng: `window, dialog, button, textfield, checkbox, switch, tab, list, row, tree, treeitem, menu, menuitem, text, image, terminal, editor, chart, webview, scroll`.

Cài đặt:
- GPUI: Kit widget nhận tham số `id: &'static str` (đã chốt ở SPEC-04 dòng 409) và bọc bằng `e2e::node(id, role)`; trong build không có feature `e2e` hàm này là inline rỗng. `NodeInfo` được ghi vào registry lúc paint (bounds thật), dọn khi element rời cây.
- SwiftUI: `.accessibilityIdentifier(id)` trên mọi widget Kit; container dùng `.accessibilityElement(children: .contain)`; adapter duyệt `NSApp.windows[*].accessibilityChildren()` và đọc `accessibilityIdentifier()`, `accessibilityRole()`, `accessibilityLabel()`, `accessibilityFrame()`. Widget tự vẽ (`Canvas`) phải có label (SPEC-04 dòng 476), nên cũng test được.
- Terminal, editor, webview: node cha có id, nội dung đọc bằng lệnh riêng (`terminal.*`, `text` cho editor, `webview` chỉ có bounds + ẩn / hiện).
- Hộp thoại hệ điều hành (chọn thư mục, xác nhận): `HostUi` thật bị thay bằng biến môi trường `CCM_E2E_CONFIRM=ok|cancel` và `CCM_E2E_PICK=<path>` (giữ tên đã có, `docs/env.md:48`, `SPEC-01` dòng 271).

Kiểm bắt buộc (test `ids_coverage`, chạy trong L5): duyệt `tree` của 1 bộ màn đại diện, mọi node tương tác (`button, textfield, checkbox, switch, tab, row, menuitem`) phải có `id` khớp mẫu trên, trừ allowlist `e2e/ids.allow` (ghi lý do). Lint tĩnh `scripts/lint-test-ids.mjs` quét `apps/win/src/**/*.rs` và `apps/mac/Sources/**/*.swift` tìm Kit widget thiếu `id` (cùng cách `lint-ui-strings.mjs` ở SPEC-04 mục 4.4).

### 4.4 Runner Node

`apps/e2e-native/` là workspace npm riêng (`@ccm/e2e-native`), không phụ thuộc `apps/web`.

```
apps/e2e-native/
  run.mjs
  lib/{client,launch,sandbox,assert,fixtures,report}.mjs
  scenarios/<nhóm>/<id>.e2e.mjs
  perf/{soak,latency,throughput,startup,sampler,report}.mjs
  adapters/tauri-cdp.mjs
  ids.allow
```

Mỗi kịch bản export `meta` và `run`:

```js
export const meta = { id: 'monitor-rail-filter', group: 'monitor', gate: 'G4', platforms: ['win', 'mac'], budgetMs: 45000, seed: 'monitor' }

export async function run({ app, expect }) {
  await app.click('rail.filter.input')
  await app.type('payments')
  await app.waitFor({ id: 'rail.row.s-3', visible: true })
  expect(await app.count('rail.row.*')).toBe(1)
}
```

Lệnh chạy:

| Lệnh | Việc |
|---|---|
| `node apps/e2e-native/run.mjs --platform auto --group monitor` | chạy nhóm trên nền tảng hiện tại; `auto` chọn theo OS |
| `... --gate G4` | mọi kịch bản có `gate` ≤ G4 |
| `... --only monitor-rail-filter,rail-reorder` | chọn theo id |
| `... --exe <đường dẫn>` | bản đóng gói thay vì build debug |
| `... --jobs 2 --retry 1 --shots-on-fail` | song song, chạy lại 1 lần (flaky ghi vào báo cáo), chụp ảnh khi fail |
| `... --list-skipped` | liệt kê kịch bản bị skip kèm lý do `unsupported` |
| `... --os-input` | cho phép lệnh `key {os:true}` và đo latency bằng phím OS thật; chỉ hợp lệ trong phiên riêng (mục 4.4a), chạy theo lịch đêm (C20) |
| `... --exclusive` | máy không có input của user từ ≥ 60 s mới chạy; dừng ngay khi user gõ |

Cách chạy mỗi kịch bản: tạo `Sandbox` (data dir, `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `CCM_PORT=0`, `ORRERY_E2E_PORT=0`, `ORRERY_E2E_TOKEN` ngẫu nhiên, `ORRERY_E2E_OUT`), chạy app, đọc `e2e.json` trong data dir (`{port, pid}`), nối WS, `hello`, `seed`, chạy, `app quit`, dọn sandbox. Ảnh fail chỉ giữ trong `ORRERY_E2E_OUT` của lần chạy đó; ảnh tạm xoá khi xong (mục 8.4).

Single instance là `core-instance` của SPEC-10 (một thiết kế duy nhất, X10): lock file + pipe / socket, cộng việc app native giữ mutex `dev.ccm.monitor-sim` của plugin Tauri trên Windows để 4.0 / 4.1 thấy bản native, và 4.2.x cài thêm `core-instance`. Bỏ khoá bằng `ORRERY_E2E_NO_SINGLE=1` chỉ hợp lệ theo điều kiện SPEC-10 (build có feature `e2e`, sandbox, data dir tạm); không bao giờ bỏ ở build không có feature `e2e`. Test ma trận chéo ở mục 7.1.

### 4.4a Phím OS thật và chiếm máy (X16)

- Mặc định mọi `click`, `type`, `key` đi qua event giả vào cửa sổ của app, không cần foreground; build `e2e` mở cửa sổ không activate (Windows `SWP_NOACTIVATE`, mac không gọi `NSApp.activate`).
- `os:true` và đo latency bằng phím OS thật chỉ chạy khi có `--os-input`, trong phiên riêng: runner kiểm máy không có input của user ≥ 60 s (Windows `GetLastInputInfo`, mac `CGEventSourceSecondsSinceLastEventType`) và dừng ngay khi user gõ. Lịch chạy (C20): E2E `--os-input` chạy theo lịch đêm (máy bật, không dùng), không chạy ban ngày.
- Lý do: phím test có thể rơi vào cửa sổ khác, kể cả pane Claude Code thật của chủ nhân (chạm nguyên tắc cốt lõi); ngược lại phím của chủ nhân rơi vào app test làm flaky.

### 4.5 Bảo mật

| Biện pháp | Chi tiết | Cách kiểm |
|---|---|---|
| Chỉ build debug / qa | cargo feature `e2e` không nằm trong `default` và không bật ở profile release; Swift `ORRERY_E2E` chỉ trong Debug và QA. **Tên build QA (một tên duy nhất, mục 4.1)**: Windows `cargo build --profile qa --features e2e` với `ORRERY_CHANNEL=qa` (`[profile.qa]` kế thừa `release`, `debug-assertions = off`); macOS configuration `QA`. `check-no-bridge.mjs` chỉ quét bản kênh `preview` / `stable`, không quét bản QA | `layer-rules` kiểm `Cargo.toml`; script `scripts/check-no-bridge.mjs` quét nhị phân release tìm chuỗi `orrery.e2e` (Windows `findstr`, mac `strings`), fail nếu thấy |
| Loopback | bind `127.0.0.1` (không `0.0.0.0`); từ chối `Host` khác loopback; từ chối có header `Origin` | test `e2e-proto` |
| Token | 32 byte ngẫu nhiên do runner sinh, truyền bằng `ORRERY_E2E_TOKEN`, so sánh thời gian hằng, sai thì đóng kết nối | test |
| Sandbox | `hello` trả `sandbox:true` chỉ khi data dir nằm dưới thư mục tạm của OS **và** có file `.orrery-e2e-sandbox` do runner tạo; sai thì app tự thoát | test; chống `prefs.set` / `seed` ghi vào dữ liệu thật |
| Bí mật | `tree`, `text`, `terminal.text` đi qua `secretMask` (`packages/shared/src/secretMask.ts` sang `ui-base`, R2A-10) trước khi trả; `prefs.get` không trả khoá nằm trong vault | test với chuỗi giả giống token |
| Một client | tối đa 1 kết nối đồng thời | test |
| Chặn release | `compile_error!` khi `feature = "e2e"` đi cùng `ORRERY_CHANNEL` preview / stable. **Lưu ý (R3-13)**: bản QA phải build với `ORRERY_CHANNEL=qa`; build QA với kênh preview sẽ dính `compile_error!` và không ra file, đúng ý muốn, nên không dùng kênh preview cho bản QA. Job release CI in features của `cargo metadata` và fail nếu có `e2e`; xcframework release build riêng (WP-09.14) | CI job (R1B-26) |
| Nguyên tắc cốt lõi | bridge `type` / `key` chỉ vào pane `fixture` (phát lại byte) và pane shell; vào pane Claude Code / Codex thật chỉ khi chủ nhân duyệt câu (đề xuất mặc định: không), khi đó mới ghi 1 dòng mục kiểm thử vào `docs/core-principle.md` (R2A-29, CLAUDE.md đòi duyệt trước khi thêm ngoại lệ) | `e2e-host` từ chối `type` / `key` vào pane `kind` agent trừ khi cờ duyệt bật; test `e2e-proto` |

### 4.6 Fixture cho `seed`

| `fixture` | Nội dung | Sinh bằng |
|---|---|---|
| `monitor` | N session, M subagent, trace có seed | `demo-fixture.mjs --root <sandbox> --seed` (app đọc `CLAUDE_CONFIG_DIR`) |
| `workspace` | tab, layout, pane shell chạy lệnh in định kỳ | `Desk` thật + lệnh shell cố định (`soak-print`, mục 6.4) |
| `prefs` | bộ pref theo bản (4.1.x, 4.2.x) để thử migrate; fixture localStorage thật **190 key** (đã ẩn dữ liệu riêng), có key > 1 MB, unicode, 3 tiền tố động (X15) | `apps/e2e-native/fixtures/prefs/<bản>.json` (xuất từ localStorage thật đã ẩn dữ liệu riêng) |
| `git-repo` | repo mẫu có nhánh, conflict, stash | script `fixtures/git-repo.mjs` dùng `git` thật trong sandbox |
| `files` | cây file nhiều loại (md, json, ảnh, 20k dòng) | script |
| `telegram` (R2B-15) | server Bot API giả trên loopback (`getUpdates`, `sendMessage`, callback query), chọn bằng biến `CCM_TELEGRAM_URL_OVERRIDE=http://127.0.0.1:<port>` chỉ đọc trong cấu hình `QA`; có tài khoản đã pair và tài khoản lạ | `apps/e2e-native/fixtures/telegram.mjs` |
| `phone` (Y8) | điện thoại giả ở phía kia của `host-core` thật: client `core-remote-proto` + relay local, giữ khoá E2E đã pair; không tự xưng "Orrery Desk" | `apps/e2e-native/fixtures/phone.mjs` (dùng lại `apps/pwa/e2e/peer`) |

### 4.7 Phạm vi lệnh theo nền tảng

| Việc | Windows (GPUI) | macOS (SwiftUI) |
|---|---|---|
| Cây node | registry lúc paint | duyệt accessibility |
| `click`, `type`, `key` | đưa event vào `Window` của GPUI (cách gọi chính xác chưa kiểm: WP-09.4 xác nhận API `simulate_*` / dispatch) | `NSEvent` gửi vào `NSWindow`; `os:true` dùng `CGEvent` |
| `screenshot` | đọc lại từ swap chain hoặc `Windows.Graphics.Capture` (chọn ở spike, chưa kiểm khả năng GPUI) | `bitmapImageRepForCachingDisplay` trên content view (không cần quyền quay màn hình) |
| `metrics.rssPrivate` | `GetProcessMemoryInfo` `PrivateUsage` | `proc_pid_rusage` `ri_phys_footprint` |
| `frames` | callback sau `present` của GPUI (chưa kiểm hook) | `CADisplayLink` / `CVDisplayLink` của cửa sổ |

### 4.8 Chuyển từng E2E hiện có sang native

Cột "Quyết định": **Giữ** = viết lại kịch bản trên bridge, cùng ý; **Mới** = viết lại có đổi vì UI đổi (menu hệ thống, titlebar); **Bỏ** = không còn trên native. Mọi kịch bản mới nằm `apps/e2e-native/scenarios/<nhóm>/`. Cổng = cổng phase có feature đó (PLAN mục 6).

| Nhóm | Script cũ | Quyết định | Kịch bản mới | Cổng |
|---|---|---|---|---|
| Khung | `window-restore`, `v112b-first-run`, `v112c-empty`, `v111q-launch-argv`, `v110-external-open`, `whats-new` | Giữ | `shell-*` (khôi phục cửa sổ, first run, empty state, launch argv, deep link `agent-monitor://`, what's new) | G3 |
| Khung | `desktop-only`, `csp` | Bỏ | CSP không còn; `desktop-only` thay bằng test khoá single instance | |
| Khung | `v90-bug-report` | Giữ | `settings-bug-report` | G10 |
| Theme | `v91-themes`, `v109-themes-all` | Mới | `theme-switch-all` (22 theme thực, đọc màu nền / chữ của 3 node trạng thái qua bridge, không chỉ `prefs`, không `getComputedStyle`) | G3 |
| Monitor | `rail`, `rail-peek`, `rail-reorder`, `sidebar`, `v103-rail`, `v111-rail-filter`, `v109-project-menu`, `v50-groups` | Giữ | `rail-*`, `monitor-groups` | G4 |
| Monitor | `v104-inbox`, `v104-clash`, `v89-pane`, `v89-session-tools`, `v102-next`, `v52-polish`, `v109-notify`, `wp112e-notify`, `v80-toasts`, `v103-polish` (tách khỏi dòng Disk, R1C T7), `v109-share-mode` (chuyển từ G8: share mode giao P4, SPEC-08a Q4-8) | Giữ | `inbox-*`, `monitor-clash`, `monitor-card-tools`, `notify-*`, `toast-*`, `share-mode` | G4 |
| Menu click | `v100-menu-bar`, `v100-menu-click`, `v100-menu-queue`, `v100-menu-toast` | Giữ (ngoại lệ 6 core principle) | `menu-*`: kiểm phím gõ vào pane đúng, không tự trả lời | G4, G5 |
| Toast trả lời chữ (mới, C6, ngoại lệ 10) | không có script CDP cũ | Viết mới | `toast-reply`, `toast-reply-closed`, `toast-reply-nolog` | G4, G5 |
| Header, footer | `v112-header`, `v109-footer-sys`, `v109-shell-done` | Giữ | `header-*`, `footer-sys`, `shell-done` | G4 |
| Workspace | `split`, `pane-drag`, `tabs-cwd`, `project-panes`, `v111q-overview`, `v118-stage`, `v112d-launch-template`, `v112-cmdhist`, `v109-shortcuts`, `v114-prompts` | Giữ | `workspace-*` | G5 |
| Terminal | `core-pty`, `term-ime`, `v109-term-search` | Giữ; `term-ime` thành `ime.replay` tự động (phát lại chuỗi Unikey / EVKey, R1B-16) + `latency.key`; IME thật vẫn QA tay ở G0, G5, G12 | `term-*` | G5 |
| Files | `explorer`, `explorer-menu`, `v103-explorer`, `file-editor`, `minimap`, `links`, `v111-send-selection`, `v67-ide`, `v69-ide`, `drawable-preview` | Giữ (editor tự viết trên TextKit 2 ở mac, C9 R3) | `files-*` | G6 |
| Git | `diff`, `split-diff`, `log`, `v103-log-diff`, `v112-stash`, `v111-wt`, `v111-checklist` | Giữ (`split-diff` hôm nay chỉ chạy classic, viết cho next) | `git-*` | G7 |
| Git | `v111-pr`, `github-accounts`, `v109-secret-guard`, `v109-diff-comments`, `v104-turn-changes` | Giữ | `git-pr`, `git-accounts`, `secret-guard`, `diff-comments`, `turn-changes` | G7, G8 |
| Agent tools | `v51-compact`, `v70-tools`, `v80-mcp`, `agent-api`, `v109-chat-view`, `v111-commit-chat`, `v111-export`, `v104-deepseek-lazy`, `extensions` | Giữ (`v51-compact`, `v80-mcp` là ngoại lệ 1, 5) | `agent-*`, `chat-*`, `mcp-*`, `extensions-*` | G8 |
| Browser, preview | `browser`, `v111-pick`, `v111-preview`, `flutter-preview`, `layout-speed` | `browser`, `v111-pick` giữ webview lâu dài (Browser pane); `v111-preview`, `flutter-preview`, `layout-speed` port native (C3), kiểm trực tiếp trên widget native | `webview-browser`, `webview-pick`; `layout-*`, `flutter-*`, `drawable-*` | G3, G9 |
| Run, Devices | `run-pane`, `run`, `devices`, `v97-device` | Giữ | `run-*`, `devices-*` | G9 |
| Remote | `v97-remote`, `v98-remote-next`, `v113-connect`, `push` | Giữ (`push` classic chỉ viết cho next); giữ `qa-remote.mjs` và chạy ở mọi cổng từ G4 (X3) | `remote-*` | G4 (`qa-remote`), G10 (phần UI) |
| Disk | 13 script: `v101-apps-ram`, `v101-diskclean-system`, `v101-diskclean`, `v101-diskmap-fast`, `v101-diskmap-host`, `v101-diskmap-ui`, `v101-dupes`, `v101-mcp-disk`, `v101-organize`, `v101-projsize`, `v101-qa`, `v101-sdk-move`, `v101-snap` | Giữ phần native; `v101-diskmap-ui`, `v101-diskmap-fast`, `v101-diskmap-host` treemap port native (C9) | `disk-*`, `disk-treemap-*` | G11 |
| Office, Map | `agent-map`; ảnh trong `v79-shots`, `v80-shots` (chưa kiểm cảnh nào) | **Bỏ** theo C1 | không có | |
| Ảnh minh hoạ | `readme-shots` | Mới | script chụp bằng `screenshot` (mục 5), chạy tay | G12 |
| Classic | các script trong `CLASSIC_ONLY` (`v25 tier2 extensions push split-diff v70-tools`) | **Bỏ** phần classic; luồng chức năng viết lại cho next (xem trên) | | |
| Chưa phân loại | `p2 p3 p4 p5 p6 t1 tier2 v25 v27 v49-open v72 v73 v76 v77b v78 loose-kit shell-agent ui-gen pane-probe` | Chưa kiểm nội dung; WP-09.11 đọc từng file, gán nhóm, lập bảng đầy đủ `docs/qa/native/e2e-map.md` | | |

Ngưỡng độ phủ: mỗi dòng "Giữ" phải có kịch bản mới (hoặc có lý do ghi rõ vì sao thành test lớp thấp hơn) trước cổng của nhóm. Bảng đầy đủ do WP-09.11 sinh ra, mỗi script cũ 1 dòng, thiếu dòng là fail `scripts/e2e-coverage.mjs` (so `ls apps/shell/e2e/*.cjs` với bảng).

`e2e-coverage.mjs` còn làm 2 việc (Y14, R2B-09): (a) đọc `meta.id` mọi file trong `apps/e2e-native/scenarios`, ánh xạ **id parity (SPEC-08a, 08b) sang tên kịch bản** ở cột "Kiểm bằng"; fail khi tên trong cột không có file, hoặc có file mà không dòng parity nào trỏ tới (trừ kịch bản khung và mục 4.9); (b) fail khi 1 dòng parity không phải "Bỏ" không có ít nhất 1 mã máy chấm (`G:`, `E:`, `S:`, `U:`); dòng chỉ `Q:` phải ghi lý do (R2B-10). Danh sách `applies_embed` của mốc 4.1 do WP-09.0 sinh, là cột của CSV `e2e-baseline-4.1.csv` (`script, run1, run2, run3, result, applies_embed, reason`; mục 7, G1, G3).

### 4.9 Kịch bản bổ sung từ review R1

| Kịch bản | Kiểm | Cổng | Nguồn |
|---|---|---|---|
| `shell-crash-recover` | `app crash {where: ui \| host-thread \| ffi}`: mở lại được ngay (khoá nhả), prefs có op cuối (flush đồng bộ, mục 7.2), `crash-<ts>.txt` / `.ips` có trong bug report, pane khôi phục theo `ccm.workspace.restoreMode` + `claude --resume`, không còn `orrery-core` cũ (crash hay buộc thoát thì PTY đóng cùng app, chốt C10/C22) | G3, G5 | R1B-15, C10/C22 |
| `monitor-stale-resync` | `app op:"lag"` tiêm `Lagged`: state stale, gửi `resync`, hết stale khi có snapshot (L0 `core-vm` có test tương ứng) | G4 | R1B-14 |
| `mcp-tools-matrix` | **gọi đủ 25 tool** của `tools.json` (Y10, R2B-04; 25 = 12 tool qua `WorkspaceHost` gồm 3 `run_*` + 13 tool Desk), đánh dấu 12 tool workspace phải trả lời khi page offline; điều kiện "ẩn cửa sổ 10 phút" thay bằng `app op:"evict"` + `clock` (không chờ thật); chạy ở mọi cổng từ **G3** đến G12, chờ ẩn thật 10 phút chỉ ở G5, G12. SPEC-01, 07, PLAN trỏ về mục này, không tự ghi số tool | G3 đến G12 | X3, R1B-04, Y10 |
| `services-always-on` | từng dịch vụ P4.0 (D1 đến D25 của SPEC-01 mục 13) còn chạy khi mọi view đóng / ẩn: summary điện thoại, `ws.*`, Telegram inbound, badge, tray, push choice; chạy ở G3 (instance `embed=app`) và từ G4 (`chrome=none`) | G3 đến G12 | X3, X23, R2A-04 |
| `services-workspace-stays-mounted` | có menu chờ, mở view Usage (route `view:usage`): `menu.queue` vẫn tới, MCP `open_session` vẫn trả lời (workspace web luôn mount, Y4) | G4 đến G5 | R2A-05, Y4 |
| `remote-host-real` | app native thật (cấu hình QA) + `phone` fixture ghép qua relay local: `ws.snapshot` đúng sau khi cửa sổ ẩn và mọi view đóng, `ws.patch` khi `seed workspace` đổi, push có 3 nhãn masked khi có menu chờ, tap nhãn gõ đúng phím (ngoại lệ 6, 7, 8); chạy `Route::Page` ở G4 rồi `Route::Native` ở G5 | G3 đến G12 | Y8, R2B-01 |
| `toast-reply`, `toast-reply-closed`, `toast-reply-nolog` | `toast-reply`: gõ chữ ở ô trên toast rồi gửi thì chữ vào đúng pane kèm Enter (ngoại lệ 10), chỉ sau 1 thao tác gửi của chủ nhân, không có thao tác thì không có byte nào vào pane; `toast-reply-closed`: pane đã đóng thì từ chối (`accepted:false`, `reason:"pane-closed"`), không gõ vào pane khác, toast báo lỗi; `toast-reply-nolog`: chuỗi mồi gõ vào ô không xuất hiện trong `notify-log`, `shell.log`, `crash-*`, bridge `vm`, bug report; secret-mask không đổi chữ gõ vào pane (chỉ che log). L0 `core-vm::notify::toast_reply` kiểm cùng 3 điều | G4 (Rd qua page), G5 (native) | C6, SPEC-05, SPEC-06 |
| `telegram-paired-submit`, `telegram-unpaired-ignored`, `telegram-send-button` | fixture `telegram` (mục 4.6): tin tài khoản đã pair có mention bot được điền vào pane project (ngoại lệ 3), tài khoản lạ bị bỏ, nút `telegram_send` gõ giá trị (ngoại lệ 4) | G4 (Rd qua page), G5 (native) | R2B-15, D19 |
| `mcp-run`, `mcp-notify`, `notify-basic`, `toast-basic`, `inbox-answer`, `menu-queue`, `shell-links`, `shell-done`, `share-mode` | tên kịch bản P4.0 mà SPEC-08a P4.0 dùng ở cột "Kiểm bằng" (Y14); mỗi tên có file trong `scenarios/<nhóm>/` (WP-09.11) | G3 đến G5 | R2B-09 |
| `no-hscroll` | offset cuộn ngang = 0 ở mọi view, mọi cỡ cửa sổ tối thiểu | mọi cổng feature | R1A-29 |
| `a11y-tab-walk` | Tab / Shift+Tab qua bridge: mọi node tương tác nhận `focused` ít nhất 1 lần, không bẫy focus ngoài dialog, Esc đóng dialog trả focus về chỗ cũ; mac thêm `performAccessibilityAudit()` mỗi màn | mọi cổng feature | R1B-17 |
| `a11y-keyboard-only` | `E:a11y-keyboard-only`: chỉ bàn phím, mở palette, đổi view, mở dialog, Tab, Esc đóng, focus trả về chỗ cũ (WP-04.12, checklist `qa/a11y.md`) | G3 | SPEC-04 WP-04.12 |
| `i18n-no-raw-keys` | duyệt `tree` các màn đại diện x 2 locale: fail khi text khớp `^[a-z][\w-]*(\.[\w-]+)+$` hoặc còn `{`; đổi locale không cần khởi động lại | G3 trở đi | R1B-19 |
| `display-dpi` | test thuần bounds với danh sách display giả (rút màn, đổi scale, toạ độ âm, màn dọc); đọc / ghi chéo `shell-appearance.json` giữa Tauri và native; checklist QA DPI 6 dòng ở G3, G5, G9 | G3, G5, G9 | R1B-18 |
| `sandbox-no-write-home` | so mtime thư mục home thật trước / sau mỗi kịch bản | G3 trở đi | R1B-27 |

### 4.10 `qa-remote.mjs` viết lại, chạy host thật (Y8, R2B-01)

Bản cũ không kiểm app desktop: phần `e2e` dùng peer giả tự xưng "Orrery Desk" (`apps/pwa/e2e/peer`), phần `rust` chạy `cargo test remote::` trong `apps/shell` và sau WP-01.7 (`git mv shell/src/remote host-core/src/remote`) bộ lọc khớp 0 test mà script vẫn báo `OK`. Bản mới (WP-01.7 sửa script, WP-09.11 thêm kịch bản):

1. **Phần `rust`**: `cargo test -p host-core remote:: -j $JIN_MAX_THREADS` trong `apps/core`, cộng `-p core-remote-proto`; script đọc tổng số test pass từ output, **0 test khớp = FAIL** (không chỉ exit code). Số test tối thiểu ghi trong `scripts/qa-remote.min.json` (ratchet: chỉ tăng).
2. **Phần host thật**: chạy kịch bản `remote-host-real` (mục 4.9) trên app native build QA (không phải peer giả): điện thoại giả ở phía kia (fixture `phone`) ghép qua relay local; kiểm summary, `ws.*`, push choice, start remote khi chưa mở cửa sổ (D15 đến D18), cả `Route::Page` và `Route::Native`.
3. **Phần PWA**: giữ E2E PWA headless của `apps/pwa/e2e` cho phía điện thoại (UI PWA), nhưng đổi peer thành app host thật thay vì `pwa-e2e-peer` ở các kịch bản có ghi `host:true`.
4. **Bản điện thoại thật** (không bắt buộc ở mỗi commit): cờ `--real-phone` ghép 1 điện thoại cắm máy qua Orrery Remote thật, chạy cùng kịch bản `remote-host-real` bằng tay có hướng dẫn; có hay không chốt C29: có đủ máy và thiết bị (Windows + Mac chạy đêm, VM, 1 điện thoại cắm máy); chạy ở G10 và G12 cùng QA tay.
5. Lịch: `qa-remote.mjs` (phần 1 đến 3) chạy ở **mọi cổng từ G3** đến G12; G4 đến G12 ghi rõ trong ma trận mục 7 là "`qa-remote.mjs` (phone) + `remote-host-real` (host)".

## 5. Snapshot, so ảnh

### 5.1 macOS: swift-snapshot-testing

- Test: `apps/mac/Tests/OrreryUITests/Snapshots/<Feature>SnapshotTests.swift`; ảnh trong `__Snapshots__/`.
- `assertSnapshot(of: view, as: .image(precision: 0.995, perceptualPrecision: 0.98, layout: .fixed(width:height:)))`; cố định `Locale`, `colorScheme`, `dynamicTypeSize`, font bundle, `accessibilityReduceMotion = true`.
- Dữ liệu từ `seed` (mục 4.6), không từ app thật. Cùng scene dùng chung giữa snapshot và E2E.
- Ghi lại baseline: `RECORD_SNAPSHOTS=1 xcodebuild test ...` chỉ khi chủ nhân duyệt diff ảnh (mục 5.5).

### 5.2 Windows: bridge + `ui-compare`

- `node apps/e2e-native/run.mjs --group shots --platform win` mở app sandbox, `seed`, cho từng scene: đặt theme / locale / kích thước (`window resize`), `waitFor {idle: 300}`, `screenshot {target:"window"}`.
- So ảnh: `python ~/.claude/jin/scripts/ui-compare.py <dir> --threshold <n> --json` (kiểm bằng `--help`: tham số `dir`, `--threshold`, `--json`; ý nghĩa ngưỡng chưa kiểm, WP-09.7 đọc script và ghi lại). Kết quả JSON vào `apps/e2e-native/out/shots/report.json`; chỉ mở ảnh diff khi FAIL (rule gom tool call).
- Phương án dự phòng nếu `ui-compare.py` không hợp: bước so pixel bằng `pngjs` như `scripts/ui-shots/compare.mjs` (sai số 4/255 mỗi kênh, `scripts/ui-shots/README.md`).

### 5.3 Ngưỡng, scene, theme

| Mục | Quy định |
|---|---|
| Ngưỡng lệch ảnh native vs baseline native | UI thường: ≤ 0,3% pixel khác (sai số 4/255 mỗi kênh); terminal và vùng chữ lớn: ≤ 0,5% (SPEC-03 mục 5.2); chart / sao Galaxy: so vùng, bỏ vùng sao động |
| Native vs baseline web (giai đoạn parity, X13) | **bỏ so pixel và so bounds px với web** (không đạt được với titlebar hệ thống C9 và widget native). Thay bằng so **cấu trúc**: tập test id + text đã dịch + thứ tự trong `tree` khớp danh sách đã chốt; ảnh native chỉ làm snapshot của chính nó sau khi chủ nhân duyệt mắt (duyệt từng màn khi xong, mục 5.5, C32) |
| Theme chụp đủ | `orrery-light`, `orrery-dark`, `galaxy` mọi scene; 3 theme cũ mẫu (đề xuất 1 sáng, 1 tối, 1 nhiều màu; chốt khi SPEC-04 chốt danh sách) chụp đủ mọi scene (chốt 2026-12-23); 16 theme còn lại (22 theme thực, X26) chỉ bảng swatch + 1 scene (SPEC-04 dòng 503) |
| Locale | `vi` mọi scene; `en` cho scene có chữ dài (Settings, dialog, rail) |
| Kích thước | 1280x800 và 375 (compact window nếu có); thêm 1 scene tại 2560 cho kiểm tỉ lệ |
| Scene tối thiểu theo nhóm | 1 scene rỗng, 1 scene đầy dữ liệu (`demo-30x6`), 1 scene lỗi / trống, 1 scene dialog chính |
| Đa màn hình / DPI | test thuần bounds + kịch bản `display-dpi` (mục 4.9); checklist QA DPI 6 dòng ở G3, G5, G9 (cổng có webview) |
| Kích thước tập ảnh | max 800 PNG mỗi nền tảng (chủ nhân chốt 2026-12-23, trước là 400); kiểm dung lượng repo, nếu > 30 MB chuyển sang Git LFS hoặc thư mục ngoài repo (câu hỏi mở Q3) |

### 5.4 Terminal

Mỗi nền tảng so ảnh của chính nó (`baseline/terminal/<case>--<theme>.png`); trang HTML đặt ảnh 2 nền tảng cạnh nhau cho người duyệt mỗi cổng (SPEC-03 mục 5.2). `term-parity.mjs` ra trang đó.

### 5.5 Cập nhật baseline

Duyệt ảnh native (C32): mỗi màn native xong thì chụp ngay, gửi ảnh qua Telegram hoặc trang duyệt để chủ nhân duyệt từng màn, không gom theo cổng; màn chưa duyệt không được ghi vào baseline. Quy trình giống golden: lệnh `--update-baseline` chỉ chạy tay; trang `diff.html` liệt kê ảnh đổi; chủ nhân duyệt; commit ảnh kèm 1 dòng vào `apps/e2e-native/baseline-changes.tsv` (ngày, scene, lý do). Baseline không bao giờ cập nhật tự động trong `npm run qa`.

## 6. Hiệu năng và soak

### 6.1 Ngưỡng C15 và định nghĩa số đo (MỘT định nghĩa duy nhất, X7)

PLAN, SPEC-03, 05, 06, 07 chỉ tham chiếu mục này, không tự định nghĩa lại. Đo **private bytes** (không phải RSS thô). 3 số đo, mỗi số một ngưỡng:

| Số | Gồm | Không gồm | Ngưỡng |
|---|---|---|---|
| **A. Process app** | private bytes của process app, tức host-core (serve store, remote, MCP, Desk) + UI | `orrery-core`, CLI agent chạy trong pane, webview con | **≤ 350 MB** (C11, chủ nhân chốt): host khoảng 100 + UI ≤ 250 |
| **A1. UI** | A trừ `host_core_bytes` (bộ đếm cấp phát của `host-core` qua allocator đếm trong build `e2e`) | host-core, webview con | ≤ 250 MB |
| **B. Webview con** | private bytes của mọi webview process do app tạo (Browser pane, webview fallback strangler; preview và treemap đã native, C3, C9) khi đang mở; ghi riêng `webview_private_mb` | | không cộng vào A; ngưỡng riêng chốt sau số đo đầu ở G3 |
| **C. `orrery-core`** | `orrery-core` x2 (pty, disk) | | ghi riêng `core_private_mb`, không có ngưỡng; theo dõi để thấy tải không dời sang đó |

Các chỉ số khác:

| Chỉ số | Ngưỡng | Cách đo | Nơi đo |
|---|---|---|---|
| RAM | A ≤ 350 MB và A1 ≤ 250 MB | `metrics.rssPrivate` + sampler OS | sampler |
| Terminal pane | Windows ≤ 15 MiB, mac ≤ 20 MiB mỗi pane | SPEC-03 | sampler |
| CPU khi ẩn | < 1% một nhân | trung bình theo giờ, cửa sổ ẩn (`window hide`); ghi thêm `cpu_core_pct` (không chặn) | sampler |
| Gõ tới hiện chữ | < 16 ms (p95; ghi cả p50, p99) | cổng lấy số ngoài app (PresentMon / Instruments) hoặc `os:true` trong phiên `--os-input`; số `latency.key` của bridge chỉ để theo dõi xu hướng (mục 6.3) | ngoài app |
| Mở app | < 1,5 s tới thấy Monitor | `startup.mjs`: từ lúc spawn process tới lúc node `monitor.board` visible và có ≥ 1 thẻ | bridge |
| Điều kiện đo | 8 giờ, 6 pane terminal, cửa sổ ẩn | kịch bản mục 6.4 | máy chủ nhân |
| Kịch bản dùng thật ở G5 (R1A-07) | 6 terminal + 2 pane web + Browser pane, ngưỡng so với baseline Tauri 4.1.x cùng kịch bản, không so 250 MB | `soak.mjs --scenario real` | máy chủ nhân |

Định nghĩa "private":
- Windows: `PROCESS_MEMORY_COUNTERS_EX2.PrivateUsage` qua `GetProcessMemoryInfo`, cộng các process con có parent là process app khi tính B; đối chiếu PDH `\Process(*)\Private Bytes`.
- macOS: `proc_pid_rusage(RUSAGE_INFO_V4)` trường `ri_phys_footprint`; cộng process con khi tính B. `task_info(TASK_VM_INFO)` `phys_footprint` đối chiếu. RSS thô không dùng làm số chính vì tính cả vùng chia sẻ.
- `phys_footprint` (mac, tính cả bộ nhớ nén) và `PrivateUsage` (Windows) khác bản chất nhưng dùng cùng ngưỡng: báo cáo ghi rõ; thêm 1 phép đo tham chiếu `vmmap --summary` ở G5 (R1B-29).

Số host nhàn (khoảng 100 MB) là số ước: đo thật ở **P0** trên Tauri 4.1.x (process shell trừ WebView2) để thay thế (WP-09.8a, 09.9), đo lại ở G1 trên 4.2 (R2A-17). SPEC-05 mục 9.5 và SPEC-06 mục 7.5 không có bảng chia riêng, chỉ trỏ bảng 6.6. Số tham chiếu có sẵn: `Orrery.exe` 109 MB đã chứa serve nhúng (`.planning/BACKLOG-native-ui.md:9-11`).

### 6.2 Sampler

`apps/e2e-native/perf/sampler.mjs`: chạy ngoài app (tiến trình Node nhẹ, priority thấp), mỗi 10 giây ghi 1 dòng CSV; không phụ thuộc bridge để số đo vẫn có khi bridge treo.

| Cột CSV | Nguồn |
|---|---|
| `t_s`, `iso` | đồng hồ monotonic, giờ thật |
| `app_private_mb`, `app_ws_mb`, `children_private_mb` | mục 6.1 |
| `host_core_mb` (từ allocator đếm của `host-core`, cấu hình QA; chỉ có ở lượt QA của soak, không có ở lượt release) | mục 6.1 số A1 |
| `webview_private_mb` | mục 6.1 số B |
| `core_private_mb` (`orrery-core` x2, ghi riêng, không tính vào A) | cùng cách |
| `cpu_app_pct`, `cpu_children_pct`, `cpu_core_pct` | delta `GetProcessTimes` / `ri_user_time + ri_system_time` chia delta thời gian, phần trăm 1 nhân |
| `threads`, `handles` (Win) / `fds` (mac) | phát hiện rò |
| `gpu_mb` (Win, nếu đọc được qua PDH `GPU Process Memory`; chưa kiểm) | tham khảo |
| `frames_p95_ms`, `frames_n` | `metrics` mỗi 60 giây khi cửa sổ hiện |
| `window_state` | `hidden` / `shown` |

Sampler gọi API OS bằng addon nhỏ hoặc lệnh: Windows `typeperf` / PowerShell dài sống (như `docs/perf/README.md`), mac `ps` + `proc_pid_rusage` qua helper Swift. Chọn ở WP-09.8a (làm ở **P0**, bản rút gọn, không phụ thuộc runner bridge: X8); ưu tiên helper Rust `perf-probe` (bin trong `apps/core/crates/e2e-proto` hoặc crate riêng) vì dùng 1 mã cho 2 OS (`windows-sys`, `libc`).

### 6.3 Độ trễ gõ

Mục tiêu: từ lúc phím vào app tới frame đầu tiên có ký tự.

1. `latency.key {paneId, text, n}`: bridge ghi `t0` (monotonic, ns) ngay trước khi đưa event phím vào đường input bình thường của pane.
2. Ký tự đi qua PTY, echo về, vào model `term-core`, tăng `grid_gen`.
3. Renderer sau khi **present frame** kiểm `grid_gen` đã chứa ký tự mong đợi ở vị trí con trỏ thì ghi `t1`. Mẫu = `t1 - t0`.
4. Lặp `n` = 200 lần, cách nhau 50 đến 150 ms ngẫu nhiên (tránh trùng nhịp frame), 3 điều kiện: pane trống (shell nhàn), pane khác đang stream 1 MB/s, đã mở 6 pane.
5. Báo p50, p95, p99, max; lỗi nếu có mẫu > 50 ms.
6. Kiểm chéo ngoài app: Windows PresentMon / ETW (`WM_KEYDOWN` tới `Present`, như S1 kịch bản 3), mac Instruments; chênh giữa số bridge và số ngoài app ghi vào báo cáo (nếu lệch > 4 ms thì số bridge bị nghi).
7. Giới hạn đã biết: số bridge không gồm độ trễ phần cứng bàn phím + màn hình; phần đó ghi "không đo".
8. `t0` của bridge ghi trước hàng đợi event OS và vòng lặp GPUI / AppKit nên bỏ qua đúng chỗ GPUI hay trễ: **cổng p95 < 16 ms lấy số ngoài app** (PresentMon / Instruments) hoặc `os:true` trong phiên `--os-input`; số bridge chỉ để theo dõi xu hướng (R1B-22).

Throughput terminal: `throughput.mjs` tạo file 100 MB (`node -e` ghi, hoặc `fsutil file createnew` / `mkfile`), chạy `cat` (Git Bash / zsh) và `Get-Content -Raw` (PowerShell) trong pane; đo thời gian tới khi prompt trở lại (`terminal.text` thấy prompt), CPU app trong lúc chạy, `frames` (không frame > 33 ms ở p99), input vẫn nhận (gõ 1 ký tự giữa chừng, đo `latency.key`). Đạt theo S1 mục 1 (≤ baseline xterm WebGL, CPU UI ≤ 1 nhân).

Thời gian mở app: `startup.mjs` chạy 10 lần "process mới" (cache file của OS vẫn ấm; trước đây gọi nhầm là "lạnh") và 10 lần ấm; thêm 1 lần lạnh thật sau khởi động lại máy ở G5 và G12 (R1B-22), lấy trung vị và p90; pass khi trung vị "process mới" < 1,5 s (Q4: chốt dùng lạnh hay ấm; đề xuất cả hai, ngưỡng cho "process mới", số lạnh thật ghi báo cáo).

### 6.4 Kịch bản soak 8 giờ

**Chủ nhân 2026-12-22: chạy 1 giờ thay 8 giờ ở mọi cổng** (`--hours 1`, ngưỡng dốc ≤ 4 MB/giờ, các ngưỡng khác giữ nguyên). Mốc "mỗi 2 giờ" bên dưới làm 1 lần ở phút 30.

| Mốc | Việc |
|---|---|
| T-0 | sandbox mới; **G5 và G12 chạy 2 lượt (Y9, R2B-02)**: lượt **Q** dùng build QA (có bridge, tối ưu như release): chấm A1, điều kiện 4 (`latency.key`) và 6 (nội dung pane, so tổng dòng scrollback qua `terminal.text`); lượt **R** dùng **bản release đã ký**, chỉ sampler ngoài, wake bằng OS (`ShowWindow`, `NSRunningApplication.activate`): chấm số A, CPU, độ dốc, crash, gõ bằng PresentMon / Instruments. Báo cáo ghi chênh A giữa lượt Q và lượt R (chênh do allocator đếm và bridge). Các cổng khác dùng build QA 1 giờ; `seed workspace`; chạy `node scripts/demo-fixture.mjs --sessions=6 --subagents=3 --duration=29400` |
| T+0:00 | mở 6 pane shell, mỗi pane chạy `node apps/e2e-native/perf/soak-print.mjs --rate=<n>` (lệnh mới, WP-09.8b): in dòng có màu ANSI, thỉnh thoảng cursor-move, mỗi pane khác tốc độ (10, 50, 200, 1 000, 5 000 byte/s và 1 pane đứng im); thêm 1 pane phát lại fixture byte Claude Code TUI dài (`term-record`) lặp suốt soak (R1B-31) |
| T+0:10 | warm-up xong, ghi mốc; `window hide` |
| T+0:30 đến T+8:00 | sampler 10 s liên tục |
| mỗi 30 phút | "wake": `window show`, `waitFor idle`, `latency.key n=50`, `screenshot` 1 ảnh vào thư mục tạm, kiểm không có node lỗi, `window hide`; ghi `wake_*` vào CSV |
| mỗi 2 giờ | thao tác ngắn: mở / đóng 3 dialog, đổi theme, đổi locale, mở Settings (thử rò khi đổi trạng thái); rồi ẩn |
| T+8:00 | `metrics` cuối, `app quit`, kiểm `orrery-core` thoát sạch; dọn sandbox |

Điều kiện pass (tự động, `report.mjs`):
1. `max(app_private_mb) ≤ 350` (số A) và `max(app_private_mb - host_core_mb) ≤ 250` (số A1) (trừ 10 phút warm-up đầu và đỉnh 60 giây sau mỗi wake). Lượt R (không bridge) chỉ chấm số A ≤ 350; A1 chấm ở lượt Q.
2. Độ dốc hồi quy tuyến tính của `app_private_mb` từ giờ 1 tới giờ 8 ≤ 2 MB/giờ (phát hiện rò); `handles` / `fds` không tăng liên tục.
3. Trung bình `cpu_app_pct` trong các giờ cửa sổ ẩn < 1,0; không giờ nào ≥ 1,5.
4. Mọi wake: `latency.key` p95 < 16 ms (lượt Q; lượt R lấy số ngoài app).
5. Không panic, không crash, `shell.log` không dòng lỗi mới ngoài allowlist. "Crash" định nghĩa (R1B-32): process app chết ngoài ý user, hoặc `orrery-core` chết, hoặc webview fallback `Crashed` lặp; dùng cùng định nghĩa cho điều kiện 5 ngày dogfood (mục 8.2).
6. 6 pane còn sống, nội dung pane không rác, scrollback không mất (so tổng dòng; chấm ở lượt Q, lượt R chỉ kiểm pane còn sống bằng sampler `children`).

Mỗi cổng G5, G12 vì vậy có **2 lượt x 8 giờ x 2 nền tảng** (4 lượt máy, chạy lần lượt, không song song); thời gian ghi ở mục 7.5.

Chạy riêng một máy, không chạy song song việc nặng khác (T10); chủ nhân biết trước vì chiếm 1 nhân. Lần soak đầy đủ: G3 (lần đầu, chỉ khung), G5 (C15 đạt), G12 (cuối, trên cả Windows và macOS). Các cổng khác chạy bản rút gọn 1 giờ (`--hours 1`) với cùng điều kiện pass nhưng ngưỡng dốc ≤ 4 MB/giờ.

### 6.5 Baseline Tauri 4.1.x

PLAN mục 5 đòi đo baseline đúng kịch bản C15. Cách làm:
- `adapters/tauri-cdp.mjs` cài `window hide/show`, `metrics` (từ sampler OS, `frames` từ `requestAnimationFrame` đếm trong page), `latency.key` (đo `keydown` tới `requestAnimationFrame` sau khi xterm vẽ; không so tuyệt đối với native, ghi chú sai khác), `startup`, `seed` (cùng `demo-fixture.mjs`).
- Chạy cùng `soak.mjs --target tauri --exe <bản 4.1.x đã cài>` một lần ở **P0** (X8: sampler WP-09.8a + WP-09.9 dời vào P0, trước mọi spike; adapter dùng `apps/shell/e2e/cdp.cjs` có sẵn nên không chờ runner WP-09.3) và lặp lại khi chủ nhân thay máy / OS; lưu `docs/perf/native/baseline-tauri-4.1.x-<os>.csv` + `.json` tóm tắt.
- Số tham chiếu có sẵn: WebView2 7 process 725 MB private, ~38% một nhân, `Orrery.exe` 109 MB, `orrery-core` x2 568 MB (bản 4.0.11, 6,5 giờ, `--hidden`; `.planning/BACKLOG-native-ui.md:9-11`). Baseline mới ghi đè bảng này nếu khác; số host nhàn (process shell trừ WebView2) từ baseline thay số ước 100 MB ở mục 6.1.
- Cũng đo trên macOS (trước đây chỉ có `docs/perf/4.0.0-tauri-darwin.json` 1,8 KB, nội dung chưa kiểm).

### 6.6 Ngân sách RAM theo nhóm feature (cộng đúng tổng, có dòng host; X7)

Đề xuất khởi đầu, chốt lại ở G3 khi có số đo đầu tiên (`metrics` theo nhóm bằng cách mở từng view trên sandbox trống, trừ nền). Tổng UI (A1) = 250 MB, cộng host = tổng A = 350 MB (mục 6.1). Cột mac khác Windows vì pane SwiftTerm 20 MiB (6 pane = 120 MB, X7); phần chênh 30 MB nhượng từ Khung app, Files, Git, Disk và Dự phòng. Ngưỡng 350 đã chốt (C11); cột mac theo đề xuất.

| Nhóm | Win MB | mac MB | Căn cứ |
|---|---|---|---|
| **host-core** (serve store, remote, MCP, Desk; không phải UI) | 100 | 100 | số ước, thay bằng host nhàn đo ở P0 |
| Khung app (cửa sổ, theme 22, font ~5 đến 6 MB đĩa, i18n 8 452 x 2, tray, menu) | 40 | 35 | SPEC-04 |
| Monitor + rail + inbox (state `core-vm`, 30 session x 6 subagent) | 30 | 30 | audit: snapshot 145 đến 171 KB; khớp SPEC-08a P4.5 |
| Workspace + terminal, 6 pane | 90 | 120 | Win 6 x 15 MiB, mac 6 x 20 MiB |
| Files + editor | 25 | 20 | tệp 20k dòng, S7 |
| Git (diff, graph) | 15 | 10 | |
| Agent tools + palette + chat | 10 | 10 | |
| Run + Devices | 10 | 10 | |
| Settings + Telegram + Remote | 5 | 5 | |
| Disk + Usage + History (gồm treemap / sunburst native) | 15 | 10 | |
| Dự phòng | 10 | 0 | |
| **Tổng UI (A1)** | **250** | **250** | cộng đúng: Win 40+30+90+25+15+10+10+5+15+10; mac 35+30+120+20+10+10+10+5+10+0 |
| **Tổng process app (A)** | **350** | **350** | A1 + host-core |

Cột mac của Files / Git / Disk thấp hơn con số trong SPEC-08a P6.5, P7.5 và SPEC-08b P11.5 (viết theo cột Win): các spec đó đọc theo bảng này khi đo trên mac.

Webview giữ lâu dài chỉ còn Browser pane (preview và treemap đã native, C3, C9), chỉ có khi user mở; đo riêng thành số B `webview_private_mb`, không cộng vào A, A1 (Q5 đã chốt theo hướng này; số B mở rộng theo kịch bản "dùng thật" ở mục 6.1).

Mỗi cổng feature thêm bước: `perf/budget.mjs --group <nhóm>`: mở view / pane nhóm đó trong sandbox có fixture chuẩn, chờ ổn định 2 phút, so mức tăng so với nền; fail nếu vượt ngân sách nhóm > 20%.

### 6.7 Báo cáo

`perf/report.mjs` nhận CSV, ghi `docs/perf/native/<nhãn>-<os>.html` một file, offline:
- Biểu đồ đường: `app_private_mb`, `cpu_app_pct`, `threads` / `handles` theo thời gian, 2 vạch ngưỡng RAM (350 MB trên `app_private_mb` = số A, 250 MB trên `app_private_mb - host_core_mb` = số A1) và vạch 1% CPU, tô vùng ẩn / hiện.
- Biểu đồ cột: độ trễ gõ p50 / p95 / p99 mỗi lần wake; histogram.
- Bảng: kết quả từng điều kiện pass, so với baseline Tauri (cột cạnh nhau), hồi quy độ dốc.
- Nguyên tắc: không dùng thư viện biểu đồ tải mạng; SVG tự sinh (làm theo skill `web-design` / `dataviz`, một file, dark + light).

## 7. Ma trận test theo phase và cổng

Ký hiệu: L0 đến L7 theo mục 2. "Bộ" là gói lệnh. Ngưỡng đạt ghi cụ thể.

| Cổng | Lớp chạy | Bộ cụ thể | Ngưỡng đạt |
|---|---|---|---|
| G0 | L6, L7 | spike S1 đến S7 (kịch bản trong SPEC-03 mục 6, PLAN mục 5); **baseline Tauri 6.5 và sampler (WP-09.8a, WP-09.9) chạy ngay ở P0, trước mọi spike (X8)**; `qa-do` cho tray / notification S4 | 7 spike đạt hoặc có phương án thay được duyệt; baseline Tauri 4.1.x có CSV (gồm số host nhàn); QA tay IME (S3) có video |
| G1 | L0, L2, L5 cũ | `cargo test --locked -j 4` (`apps/core`, `apps/shell`); `npm test`; **mốc E2E 4.1 (WP-09.0: chạy 129 script CDP trên 4.1.0, mỗi script 3 lần, ra `docs/qa/native/e2e-baseline-4.1-{mac,win}.csv` pass / fail / flaky)** rồi E2E CDP cũ theo từng WP (SPEC-01 mục 8) so với mốc **theo tập, không theo số đếm (R2B-08)**: WP-09.0 ra CSV theo tên script, cột `applies_embed` (yes / no + lý do; Tauri-only như `desktop-only`, `csp`, `window-restore`, `v111q-launch-argv` và 6 script `CLASSIC_ONLY` là `no`; loại helper `cdp.cjs`, `run.cjs`, `ui-gen.cjs` khỏi mẫu số); mọi script `pass` ở mốc và `applies_embed=yes` phải pass, script mới đỏ là fail cổng, 1 script hỏng không được bù bằng script khác pass; `host-core/tests/headless.rs`; `ui-api/tests/{inventory,contract}.rs`; test migrate prefs (mục 7.2); test vault (mục 7.3); L0 `core-pty` `stdin_eof_closes_all_sessions` + `no_orphan_after_host_kill` (PTY đóng cùng app, chốt C10/C22) | 0 test đỏ; tập script pass ⊇ tập pass ở mốc 4.1; số test không giảm (1 350 core, 787 shell, 3 538 web) trừ test đã chuyển ghi rõ; migrate: **190 key** cũ qua store Rust đọc lại đủ |
| G2 | L0, L1, L2 | `cargo test -p core-vm --test golden`, `-p term-core`, `-p ui-api`; replay `core-store/tests/replay`; `node scripts/golden-export.mjs --check`; i18n parity; contrast mọi tập theme (22 theme thực + 4 alias) + 100 seed | mọi golden xanh; `golden.lock` khớp; i18n 8 452 x 2 đủ; test contrast pass; ratchet kênh `Legacy` không tăng |
| G3 | L0 đến L6 (khung) | thêm L3 Kit widget, L4 bảng swatch theme, L5 bộ smoke (`group shell`, mở app, tray, menu, deep link, single instance, updater), **chạy lại bộ CDP cũ trên webview embed của app native (Windows: WebView2 `--remote-debugging-port` chỉ trong build `e2e`; mac: CDP giả `e2e_cdp.rs` chuyển sang WKWebView) (X13)**, `scripts/instance-matrix.mjs` (mục 7.1), `shell-crash-recover`, **`qa-remote.mjs` + `remote-host-real` + `mcp-tools-matrix` (25 tool) + `services-always-on` (Y8, Y10, R2B-04: Preview đầu tiên đã đi qua bridge embed mới nên MCP và remote phải kiểm từ G3)**, L6 lần đo đầu | smoke xanh 2 nền tảng; `ids_coverage` xanh; tập script CDP `applies_embed=yes` pass trên embed ⊇ tập pass ở mốc 4.1 (G3 "đủ tính năng qua fallback" có phép đo); `qa-remote` và `mcp-tools-matrix` xanh; RAM / CPU ẩn đo lần đầu có CSV; cài + update từ Preview cũ lên mới xanh (chỉ từ Preview thứ hai trở đi); ma trận instance xanh (4 bản {4.0.11, 4.1.0, 4.2.N, Preview}; bản 5.0 vào ma trận ở G5) |
| G4 | L1, L3, L4, L5 (monitor), L7 | golden `derive::*`; `group monitor`; ảnh `monitor` x theme; checklist `QA-MON` (mục 8); **`node scripts/qa-remote.mjs` (phone) + `remote-host-real` (host), E2E `mcp-tools-matrix`, `services-always-on`, `telegram/*` (dịch vụ P4.0, mục 4.9, 4.10), chạy lại ở MỌI cổng từ G3 đến G12 (X3, Y8, Y10)**; `scripts/parity-ids-check.mjs`, `e2e-coverage.mjs` | parity checklist 100% (mỗi dòng parity, gồm 25 dòng SVC của SPEC-08a P4.0 và đủ D1 đến D25, có mã máy chấm là tên kịch bản hoặc lý do); E2E xanh 2 nền tảng; không trùng id parity; `qa-remote` + `remote-host-real` xanh; ảnh native ≤ ngưỡng 5.3 (không so với web); RAM nhóm ≤ ngân sách |
| G5 | L1 đến L7 | thêm `group workspace`, `group terminal`, `term-parity` (30 case), `latency.key`, `throughput`, soak 8 giờ **2 lượt (Q: A1, điều kiện 4, 6; R: A, CPU, dốc, crash; Y9)**, `remote-host-real` lặp với `Route::Native`, `telegram/*` Native, ma trận instance thêm bản 5.0 | cùng G4 + **C15 đạt trên Windows và macOS (A ≤ 350 ở lượt R, A1 ≤ 250 ở lượt Q)**; grid parity 100% trừ 5.3; soak pass 6 điều kiện (mỗi điều kiện ở lượt nó chấm được); gõ p95 < 16 ms; mở app < 1,5 s |
| G6 | L1, L3, L4, L5, L7 | `group files`; golden `fileLinks`, `jsonTree`, `markdown`; editor 20k dòng (S7) | như G4 + mở 20k dòng < 300 ms, gõ < 16 ms |
| G7 | như G6 | `group git`; golden `diff`, `commitGraph`; `fixtures/git-repo` | như G4 + conflict 3 chiều và diff 10 diff thật khớp golden |
| G8 | như G6 | `group agent`, `group chat`, `group mcp`; ngoại lệ 1, 5, 6 core principle | như G4 + kịch bản ngoại lệ xanh (phím chỉ gõ khi chủ nhân bấm) |
| G9 | như G6 | `group run`, `group devices` (gồm preview native), overlay trên vùng webview còn lại (S5) | như G4 + overlay trên webview xử lý đúng theo SPEC-07 |
| G10 | như G6 + QA tay thiết bị | `group settings`, `group remote`; `node scripts/qa-remote.mjs` + `remote-host-real` (đã chạy từ G3, G10 là bản đầy đủ có UI Remote; điện thoại thật chạy theo C29, có đủ); migrate pref | như G4 + `qa-remote` xanh + pairing điện thoại giữ nguyên sau migrate |
| G11 | như G6 | `group disk`, `group usage`, `group history`; treemap / sunburst native | như G4 + toàn bộ ảnh theme đủ; ngân sách: A1 ≤ 250 và A ≤ 350 (R2A-17) |
| G12 | L0 đến L7 đầy đủ | toàn bộ L0 đến L5 trên cả 2 nền tảng (kể cả `qa-remote`, `remote-host-real`, `mcp-tools-matrix`, ma trận instance); soak 8 giờ x 2 lượt (Q và R) x 2 nền tảng; migrate sạch từ 4.1.x và 4.2.x trên máy thật; `scripts/check-no-bridge.mjs` trên bản release; kiểm không còn Tauri / CodeMirror / xterm trong build native | C15 đạt; không test đỏ; không còn dependency cấm; QA tay full checklist |

### 7.1 Ma trận single instance chéo (X10)

`scripts/instance-matrix.mjs` (WP-09.16), chạy trên VM Windows + mac ở G3 và G5: {4.0.11, 4.1.0, 4.2.N, Preview} ở G3, thêm 5.0 ở G5 (bản 5.0 chưa tồn tại ở G3, R2B-13); sau G5 Preview dừng (C13), từ G6 bỏ cột Preview, x thứ tự mở (A trước, B trước, cùng lúc) x kiểu mở (icon, deep link `agent-monitor://`, autostart `--hidden`). Kỳ vọng: đúng 1 process giữ data dir, bản mở sau `link` tới đúng bản đang chạy hoặc bị chặn có thông báo, không ai bind lại cổng 4317. Thêm hàng "crash Preview rồi mở 4.2 / 5.0": app mới spawn `orrery-core` mới rồi mới ghi `instance.json`; terminal cũ đã đóng cùng Preview, pane khôi phục bằng `--resume` (C10/C22, C23). Thêm L0 `core-instance`: khoá nhả khi app chết (handle / fd không kế thừa sang `orrery-core`); test trên Windows rằng app native giữ mutex `dev.ccm.monitor-sim` nên 4.0 / 4.1 mở sau bị chặn.

### 7.2 Test prefs (X15)

L0 + E2E, WP-02.5 / WP-09.15: (a) fixture localStorage thật **190 key** đọc lại đủ, gồm key > 1 MB, unicode, 3 tiền tố động; (b) kill -9 ở 50 / 150 / 240 ms sau `setItem`, mở lại giá trị còn (op có `rev` **theo từng key** `revs: {key: n}` trong `prefs.json` và `ccm-shell.prefsRevs` trong localStorage, merge theo key; serve mode không đè localStorage mới hơn; Y12); test `newer_merge_does_not_override_newer_native_key`; (c) flush đồng bộ khi quit, `beforeunload`, trước chạy installer và trước panic hook (panic hook dùng `try_lock` có deadline 200 ms trên bản sao snapshot cuối, không chờ khoá vô hạn; test `panic_while_prefs_locked_still_exits`; Y12); (d) giá trị > 4 MB báo lỗi rõ ở Diagnostics và nằm trong backup; (e) mã hoá ngược: Rust ghi mọi `PrefKey<T>`, vitest đọc `prefs.json` đó bằng đúng hàm `read` của store (chạy ở G2 và trước mỗi bản 5.x); (f) `merge_after_tombstone_gc`.

### 7.3 Test vault (X12)

L0 trong `apps/shell/src/vault.rs` với `Secrets` giả (hôm nay `get_password().ok()` nuốt lỗi ở `:28`, và `:168-187` sinh khoá master mới khi đọc lỗi): (a) `Mem` trả `Err(Denied)` thì `available() == false` và không có lời gọi `set`; (b) `Err(Denied)` rồi `Ok` thì vẫn giải được giá trị `o1:` cũ; (c) chỉ tạo khoá khi lỗi là `NoEntry`; (d) dấu vân tay khoá (8 byte đầu SHA-256, `ccm/vault.id`) khác thì không seal gì mới và hiện cảnh báo. Test máy thật (WP-10.4, cổng G3): 4.1 ad-hoc tạo mục, rồi 5.0 Developer ID đọc, rồi Preview đọc; mỗi bước bấm cả Deny và Always Allow; `data-snapshot.mjs` kiểm mọi giá trị `o1:` còn giải được. Sửa bug này thuộc 4.2.0, làm trước mọi thay đổi chữ ký (SPEC-01, SPEC-10). Chủ duy nhất của việc sửa và test vault là WP-01.V; WP-10.0 và WP-09.16 chỉ tham chiếu, không có bước riêng (R2B-20, Y11).

### 7.2a Test dữ liệu chéo kênh: D5, D8, D12 (Y16, R2B-16)

Kế hoạch ở SPEC-10 mục 4.6 (3 dòng mới); test ở đây:
- **D5 sessionStorage** (queue prompt, lịch resume trong phiên mất khi "Thoát và mở" đổi kênh): hộp thoại đổi kênh liệt kê "prompt queue, lịch resume trong phiên sẽ mất"; E2E `migrate-switch-channel-dialog` kiểm có chữ đó (`tree`) và kiểm sau khi mở lại bản kia queue rỗng nhưng `prefs` còn đủ.
- **D8 profile WebView2 dùng chung** (Windows): thoát bản chính rồi mở Preview trong 2 giây khi process WebView2 cũ còn sống (env option khác): `instance-matrix.mjs` thêm hàng `open-within-2s`; kỳ vọng WebView2 tạo được, không treo, không mất `Local Storage`. L0 kiểm env option của 2 kênh giống nhau hoặc dùng profile riêng theo kênh.
- **D12 đường dẫn exe trong config Codex / DeepSeek**: `rg` quét mã tìm chỗ ghi đường dẫn exe tuyệt đối vào file ngoài data dir (`~/.codex/config.toml`, `~/.codewhale`) (WP-10.4); L0 `no_abs_exe_path_in_external_config` trên sandbox; E2E đổi thư mục cài 4.x sang 5.x rồi mở pane Codex / DeepSeek không lỗi "không tìm thấy exe".

### 7.4 Kiểm trùng id parity (X24)

`scripts/parity-ids-check.mjs` (WP-09.11): quét `SPEC-08a` và `SPEC-08b`, lấy id ở **vị trí đầu hàng bảng** dạng `^\| [A-Z]+-[0-9]{3}[a-z]? \|` (chỉ đếm đầu hàng, vì id được nhắc trong văn bản nhiều lần, R2B-19) và id QA tay dạng `^\| QA[0-9A-Z]*-[A-Z]+-[0-9]+[a-z]? \|` (R2A-13: 08a dùng tiền tố `QA8A-`, 08b dùng `QA8B-`, SPEC-09 dùng `QA-`); fail khi một id đầu hàng xuất hiện 2 lần ở bất kỳ chỗ nào của 2 file, hoặc khi cùng một prefix xuất hiện ở cả 2 file. Kiểm thêm: mọi `D<n>` của SPEC-01 mục 13 có ít nhất 1 dòng SVC; mọi dòng không phải "Bỏ" có ít nhất 1 mã máy chấm. Prefix đã chốt khác nhau (08a giữ `ACC`, `ATT`, `CLS`, `EXT`, `KEY`, `LAY`, `STS`; 08b dùng `ACCT`, `ATCH`, `CLSH`, `XTN`, `SKEY`, `LPRV`, `STAT`). Chạy trước `e2e-coverage.mjs` (khoá theo id) và ở mỗi cổng.

Chạy ở đâu: tất cả trên máy (T1). CI (`desktop.yml`, `test.yml`) chỉ build và `cargo test` không cần UI; ghi chú: `cargo test` của `apps/win` có thể chạy trên CI Windows nếu `#[gpui::test]` không cần GPU thật (chưa kiểm; Q6).

### 7.5 Thời gian và máy theo cổng (Y15, R2B-06, R2B-13)

Giới hạn 90% CPU / RAM áp cho runner (mục 9.3). "Đêm" = chạy 1 mình, chủ nhân không dùng máy. Ước tính của R2B, đo lại ở G3 rồi ghi số thật vào `docs/perf/native/gate-times.csv`:

| Bộ | Thời gian ước | Máy | Khi nào |
|---|---|---|---|
| Bộ **nhanh** mỗi commit (mục 9.3) | ≤ 10 phút | máy dev, nền tảng hiện tại | mỗi commit, ngày |
| 1 kịch bản E2E gồm mở app + seed + thoát | 30 đến 45 s | máy dev | |
| E2E đầy đủ (~430 kịch bản) | 2 đến 3,5 giờ / nền tảng ở `--jobs 2`, chạy nhóm cùng `seed` trong 1 lần mở app (`--reuse-app` theo nhóm) | Windows, Mac | đêm, mỗi cổng |
| WP-09.0 mốc 4.1 (129 script x 3 lượt) | 1 đến 6,5 giờ / nền tảng | Windows, Mac | đêm, 1 lần |
| G3 | L0 + L5 khung + `qa-remote` + `mcp-tools-matrix` + ma trận instance 4 bản: 4 đến 6 giờ / nền tảng | Windows, Mac, VM sạch (Windows 10 không WebView2, macOS 14, macOS 15) | đêm |
| G4 đến G11 | L1, L3, L4, L5 nhóm, soak 1 giờ, `qa-remote` ~10 phút: 3 đến 5 giờ / nền tảng | Windows, Mac | đêm |
| G5 | G4 + soak 8 giờ x 2 lượt (Q, R) x 2 nền tảng + ma trận instance 5 bản (90 tổ hợp) + 1 lần chờ ẩn thật 10 phút + khởi động lạnh thật + 5 ngày dogfood | Windows, Mac, 3 VM | soak: 4 đêm liên tiếp (2 nền tảng x 2 lượt); ma trận: 1 đêm |
| G12 | như G5 + migrate 4.1.x / 4.2.x trên máy thật + `check-no-bridge.mjs` | Windows, Mac, 3 VM | tương tự G5 |

Hai kịch bản chờ ẩn 10 phút (`mcp-tools-matrix`, `services-always-on`) dùng `app op:"evict"` và `clock` ở mọi cổng, chờ thật chỉ ở G5 và G12; luật "kịch bản > 60 s phải tách" giữ nguyên, ngoại lệ có tên là 2 lần chờ thật này (`budgetMs` ghi rõ). Điện thoại thật cho `qa-remote --real-phone` có sẵn (C29).

### 7.6 Chạy cổng: ai chạy, máy, lệnh, ngưỡng, nơi lưu (R3 Z7, Z10)

Một lệnh cho mọi cổng: `node scripts/gate.mjs G<n> --part fast`, `--part night` hoặc `--part manual`, thêm `--os win` hoặc `--os mac` (WP-09.17). Dữ liệu chạy nằm ở `docs/qa/native/gates.json` (bảng dưới là nguồn của file đó); kết quả mỗi lần chạy ghi `docs/qa/native/gates/G<n>-<ngày>.md` (mỗi nền tảng một mục) cộng `G<n>-<ngày>.csv` (lệnh, exit code, số test, thời gian, link ảnh diff). Checklist QA tay giữ ở `.planning/native-ui/qa/<nhóm>.md` làm mẫu, không sửa khi chạy; tick ghi vào file kết quả. Ba phần:

- `fast`: L0, L1, L2, `parity-ids-check`, `e2e-coverage`, golden; **agent tự chạy** (lệnh build theo C31, `build.agentBuild`).
- `night`: E2E đầy đủ, ma trận VM, soak, E2E `--os-input`; **chạy theo lịch đêm** (máy bật, không dùng; soak 8 giờ và bản phát hành do chủ nhân bật). E2E nhóm của từng WP do agent tự chạy lúc làm WP (C31).
- `manual`: QA tay, dogfood; ảnh native không gom theo cổng mà duyệt từng màn khi xong (C32, mục 5.5); **chủ nhân ký** bằng dòng `OK <tên> <ngày>` trong file kết quả.

Một cổng chỉ đóng khi cả 2 nền tảng đạt; nền tảng xong trước được đi tiếp, lệch tối đa 1 phase so với nền tảng kia (C34).

| Cổng | Ai chạy | Máy | Lệnh | Ngưỡng | Nơi lưu |
|---|---|---|---|---|---|
| G0 | agent (`fast`: kiểm 7 `REPORT.md`, CSV baseline); chủ nhân duyệt S3 IME, S4 tray (`manual`) | Windows + Mac (spike theo nền tảng của nó) | `gate.mjs G0 --part fast`; `--part manual` | 7 spike đạt hoặc có phương án thay được duyệt; baseline Tauri 4.1.x có CSV (gồm host nhàn); IME có video | `docs/qa/native/gates/G0-<ngày>.md`, `spikes/native/<sN-tên>/REPORT.md`, `docs/perf/native/baseline-4.1-<os>.csv` |
| G1 | agent (`fast`); agent tự build Tauri và chạy E2E CDP cũ theo C31 (`night` chỉ cho phần chạy đêm) | Mac (Rust chung), Windows (E2E CDP) | `gate.mjs G1 --part fast`: `cargo test --locked -j 4` ở `apps/core`, `apps/shell`, `npm test`, `headless.rs`, `inventory` / `contract`, prefs 7.2, vault 7.3, L0 `core-pty`; `--part night`: CDP so mốc 4.1 | 0 test đỏ; tập script pass chứa tập pass ở mốc 4.1; 190 key migrate đủ (mục 7 G1) | `docs/qa/native/gates/G1-<ngày>.md`, `e2e-baseline-4.1.csv` |
| G2 | agent | Mac và Windows (`cargo test` nhẹ) | `gate.mjs G2 --part fast`: `cargo test -p core-vm --test golden`, `-p term-core`, `-p ui-api`, replay, `golden-export.mjs --check`, i18n parity, contrast | golden xanh, `golden.lock` khớp, i18n đủ, ratchet `Legacy` không tăng (mục 7 G2) | `G2-<ngày>.md`, `core-vm/tests/golden/golden.lock` |
| G3 | `night` theo lịch đêm; chủ nhân `manual` | Windows, Mac, 3 VM sạch | `gate.mjs G3 --part night`: smoke `group shell`, CDP trên embed, `instance-matrix.mjs`, `shell-crash-recover`, `qa-remote`, `remote-host-real`, `mcp-tools-matrix`, `services-always-on`, L6 lần đầu | mục 7 G3 | `G3-<ngày>.md`, `docs/perf/native/gate-times.csv` |
| G4 | agent `fast`; chủ nhân `manual` (QA-MON; ảnh đã duyệt từng màn, C32) | Windows, Mac | `gate.mjs G4 --part fast` rồi `night` (`group monitor`, `budget.mjs --group monitor`, `qa-remote`...) rồi `manual` | mục 7 G4: parity 100%, 25 dòng SVC, D1 đến D25, E2E xanh, RAM nhóm trong ngân sách | `G4-<ngày>.md`, `.planning/native-ui/qa/monitor.md` |
| G5 | agent `fast`; chủ nhân bật `night` (soak 4 đêm: 2 nền tảng x 2 lượt Q / R) và `manual` (QA tay, 5 ngày dogfood) | Windows, Mac, 3 VM | `gate.mjs G5 --part night` (gồm WP-09.8b, `term-parity`, `latency.key`, ma trận instance 5 bản) | A <= 350 MB ở lượt R, A1 <= 250 MB ở lượt Q, gõ p95 < 16 ms, mở app < 1,5 s, 6 điều kiện soak | `G5-<ngày>.md`, `docs/qa/native/g5-perf.md`, `docs/perf/native/*.csv` |
| G6 đến G11 | agent `fast`; `night` theo lịch đêm và chủ nhân `manual` | Windows, Mac | `gate.mjs G<n>` với nhóm: G6 `files`, G7 `git`, G8 `agent`, `chat`, `mcp`, G9 `run`, `devices`, G10 `settings`, `remote` (+ `qa-remote`), G11 `disk`, `usage`, `history` (+ soak tổng 2 lượt) | như G4 cộng ngưỡng riêng ở mục 7 | `G<n>-<ngày>.md`, `.planning/native-ui/qa/<nhóm>.md` |
| G12 | agent `fast`; chủ nhân `night` và `manual` | Windows, Mac, 3 VM, máy thật cho migrate | `gate.mjs G12 --part night`: toàn bộ L0 đến L7, `check-no-bridge.mjs` trên bản release, migrate từ 4.1.x và 4.2.x, `cargo tree -i tauri` | C15 đạt; không test đỏ; không dependency cấm; QA tay full checklist | `G12-<ngày>.md`, `docs/qa/native/g12.md` |

## 8. QA tay

### 8.1 Checklist mẫu: nhóm Monitor (G4)

File `.planning/native-ui/qa/monitor.md`. Id `QA-MON-nn` thuộc SPEC-09; checklist theo dòng parity của SPEC-08a dùng tiền tố khác `QA8A-MON-nn` (Y11, R2A-13), SPEC-08b dùng `QA8B-<nhóm>-nn`, nên không trùng. Chạy trên cả Windows và macOS, ghi `OK` / `FAIL <bug>` / `N/A <lý do>`. Chuẩn bị: `demo-fixture --sessions=6 --subagents=3` (hoặc dữ liệu thật của chủ nhân).

| ID | Việc kiểm | Kỳ vọng |
|---|---|---|
| QA-MON-01 | Mở app lạnh | thấy Monitor < 1,5 s, không nháy trắng |
| QA-MON-02 | Board có 6 session, mỗi session 3 subagent | thẻ đủ, thứ tự theo trạng thái, đúng như bản 4.1.x |
| QA-MON-03 | Một session chuyển running, waiting, done | màu + icon + chữ đổi (không chỉ màu), `aria` / VoiceOver đọc đúng |
| QA-MON-04 | Session chờ trả lời | xuất hiện Inbox, badge tray / dock tăng, toast có nút |
| QA-MON-05 | Bấm nút choice trên toast | phím chuẩn gõ vào đúng pane (ngoại lệ 6), không tự trả lời khi chủ nhân chưa bấm |
| QA-MON-06 | Live rail: lọc, sắp xếp, kéo đổi thứ tự cụm | giữ thứ tự sau khởi động lại |
| QA-MON-07 | Chế độ compact | cửa sổ compact đủ nội dung, không cuộn ngang |
| QA-MON-08 | Peek rail, hover | đúng như bản web; không giật |
| QA-MON-09 | Header + footer: quota, sys sample, account chip | số đúng; không hiện token khi không có dữ liệu thật |
| QA-MON-10 | Share mode bật (X20) | chỉ che tooltip, QR và nội dung notification (`app/composables/useNotifications.ts:158-161`); board, popover quota, Inbox KHÔNG đổi, đúng hành vi 4.1.x (mở rộng phạm vi che chỉ khi chủ nhân duyệt SPEC-08a Q4-8) |
| QA-MON-11 | Kill `orrery-core` (giết server PTY, mọi session mất; R2A-28) | pane `disconnected` có chữ, khôi phục theo `restoreMode` + `claude --resume`, không gắn lại session cũ, không crash |
| QA-MON-11b | Tiêm `Lagged` qua bridge (`app op:"lag"`, chỉ build `e2e`) | trạng thái stale đánh dấu rõ bằng chữ, gửi `resync`, hết stale khi có snapshot (monitor stream native chạy trong process, không qua `orrery-core`) |
| QA-MON-12 | 30 session x 6 subagent (`demo-30x6`) | cuộn mượt; CPU khi ẩn < 1% một nhân |
| QA-MON-13 | 22 theme, 2 locale | không chữ tràn, không mất tương phản |
| QA-MON-14 | Chỉ dùng bàn phím | tab qua mọi thành phần, phím tắt trong menu (mac), focus ring thấy rõ |
| QA-MON-15 | VoiceOver (mac) / Narrator (Win) | đọc tên + trạng thái thẻ; mức Narrator theo giới hạn GPUI (C11) |
| QA-MON-16 | Ẩn cửa sổ 10 phút | CPU < 1% một nhân (Task Manager / Activity Monitor) |
| QA-MON-17 | Đổi DPI / kéo sang màn khác | không vỡ layout |
| QA-MON-18 | Tắt app, mở lại | cửa sổ, theme, pref khôi phục |

Mỗi nhóm feature khác có file `qa/<nhóm>.md` cùng khuôn, do WP feature viết dựa trên dòng parity của SPEC-08; tối thiểu 15 dòng, 30 phút chạy.

### 8.2 Dogfood kênh Preview

Từ G3 đến G5 chủ nhân dùng Orrery Preview hằng ngày (C12) song song bản chính (không cùng lúc, khoá single-instance). Sau G5 thay bản chính thì dừng kênh Preview (C13): P6 đến P11 phát thẳng bản chính, mục này không áp từ G6.
- Cuối mỗi ngày Preview chạy trên máy chủ nhân, `Orrery.exe` (Windows; tên file thống nhất `Orrery.exe` / `Orrery Preview.exe`, R2A-25) ghi `shell.log` + CSV nhẹ `metrics` mỗi 5 phút (chỉ trong kênh Preview, có công tắc, không dữ liệu nội dung).
- Mỗi tuần: `perf/report.mjs` ra báo cáo tuần từ CSV Preview (RAM, CPU ẩn, số lần crash), đưa vào `.planning/native-ui/PROGRESS.md`.
- Điều kiện trước khi thay bản chính (G5): 5 ngày dogfood liên tiếp không crash (định nghĩa ở mục 6.4 điều kiện 5), không mất dữ liệu; mọi lỗi mức cao đã có test lớp thấp tái hiện.
- Lỗi chủ nhân gặp: dùng nút "báo lỗi" có sẵn của app (bản 4.x có `v90-bug-report`; WP port ở G10) hoặc nói trong chat; con ghi `bug_pool/`.

### 8.3 Báo lỗi (`bug_pool`)

`bug_pool/` đã có trong repo (`bug_pool/config`, `bug_pool/ui`, `signatures.tsv`). Mỗi lỗi tìm thấy ở L5 đến L7:
1. 1 entry `bug_pool/<khu>/<yyyy-mm-dd>-<slug>.md`: triệu chứng, nền tảng, bản, bước tái hiện, test tái hiện (tên file + hàm), nguyên nhân, cách sửa. Tuân theo `signatures.tsv` (chưa kiểm định dạng; WP-09.12 đọc và theo đúng).
2. Mỗi entry kèm test ở lớp thấp nhất làm được (L0 nếu là logic, L3 nếu là view, L5 nếu chỉ tái hiện được cả luồng).
3. Lỗi riêng 1 nền tảng ghi `platform: win|mac|both`; lỗi parity đưa vào bảng parity của SPEC-08.

### 8.4 Quy tắc ảnh khi test

- Mặc định kiểm bằng text: `tree`, `text`, `terminal.text`, `metrics`, log, exit code. Chỉ `screenshot` khi cần nhìn bằng mắt (layout, màu, overflow, so baseline) hoặc chủ nhân yêu cầu; 1 ảnh sau lần sửa cuối, không chụp sau mỗi bước.
- Ảnh có script chấm (`ui-compare.py`, snapshot test) thì không mở; chỉ mở ảnh diff khi FAIL.
- Ảnh tự chụp lúc test (`ORRERY_E2E_OUT`, scratchpad, `/tmp`) là đồ tạm: runner xoá ở cuối lần chạy (cờ `--keep-out` để giữ), và in 1 dòng "đã xoá N ảnh tạm". Ảnh baseline (`baseline/`) và ảnh chủ nhân gửi hoặc bảo giữ thì không xoá.
- Giao việc cho subagent: ghi rule này vào prompt.

## 9. `npm run qa` mở rộng

### 9.1 Bảng map

`scripts/qa-native-map.json` (dữ liệu; `qa-fast.mjs` đọc cùng với `E2E_MAP` cũ):

```json
{
  "rules": [
    { "match": "^apps/core/crates/core-vm/", "cargo": ["core-vm"], "golden": true },
    { "match": "^apps/core/crates/term-core/", "cargo": ["term-core"], "parity": true },
    { "match": "^apps/core/crates/(host-core|ui-api)/", "cargo": ["host-core", "ui-api"], "layer": true },
    { "match": "^apps/core/crates/e2e-(proto|host)/", "cargo": ["e2e-proto", "e2e-host"] },
    { "match": "(^|/)Cargo\\.(toml|lock)$", "layer": true },
    { "match": "^apps/win/src/features/monitor/", "winTest": true, "e2e": ["monitor", "rail", "inbox"], "shots": ["monitor"] },
    { "match": "^apps/mac/Sources/FeatureMonitor/", "macTest": ["FeatureMonitorTests/MonitorTests"], "e2e": ["monitor", "rail", "inbox"], "shots": ["monitor"] },
    { "match": "^packages/mist-tokens/|themes\\.json$", "tokens": true, "shots": ["theme-swatch"] },
    { "match": "ui-base/(src/)?i18n/", "cargo": ["ui-base"], "i18n": true }
  ]
}
```

Quy tắc đọc: nhiều rule cùng khớp thì hợp tập; `golden` chạy cả `golden-export.mjs --check` (TS khớp JSON) và `cargo test --test golden`; `layer` chạy `cargo test -p layer-rules`; `parity` chạy `term-parity.mjs` (chỉ khi có app Win / mac đã build); `tokens` chạy `scripts/tokens-export.mjs --check`.

### 9.2 Lệnh cụ thể

| Việc | Lệnh | Thư mục chạy |
|---|---|---|
| Rust core | `cargo test --locked -j $JIN_MAX_THREADS -p <crate>` | `apps/core` |
| Rust Win | `cargo test --locked -j $JIN_MAX_THREADS` | `apps/win` |
| Golden TS (kiểm) | `npm test -w @ccm/web -- src/golden` | gốc |
| Golden Rust | `cargo test --locked -j 4 -p core-vm --test golden` | `apps/core` |
| Hợp đồng | `cargo test --locked -j 4 -p ui-api` rồi `git diff --exit-code packages/shared/src/gen` | `apps/core`, gốc |
| Swift | `xcodebuild test -project apps/mac/Orrery.xcodeproj -scheme Orrery -destination 'platform=macOS' -only-testing:Feature<X>Tests/<Lớp> -jobs 4` (tên project theo SPEC-06, chờ) | gốc |
| E2E native | `node apps/e2e-native/run.mjs --platform auto --group <nhóm> --jobs 2` | gốc |
| Snapshot Win | `node apps/e2e-native/run.mjs --group shots --platform win` | gốc |
| Perf nhanh | `node apps/e2e-native/perf/soak.mjs --hours 1 --target <win\|mac\|tauri>` | gốc |
| Kiểm không bridge | `node scripts/check-no-bridge.mjs <đường dẫn bản release>` | gốc |
| Lint | `node scripts/lint-ui-strings.mjs`, `node scripts/lint-test-ids.mjs` | gốc |

Bộ **nhanh** mỗi commit (Y15, R2B-07; `qa-fast.mjs --fast`, mặc định khi không có `--gate`): L0 của crate đổi, golden của module đổi, L2 nếu chạm `ui-api` hoặc `packages/shared`, typecheck, L1; không build app native, không E2E trừ khi diff chạm `apps/win` / `apps/mac` thì chạy thêm L3 của nhóm đổi và ~20 kịch bản E2E smoke (cờ `--e2e`). Ngân sách **≤ 10 phút**; `qa-fast.mjs` in ước lượng trước khi chạy và dừng khi vượt, gợi ý `--gate` hoặc để bộ đầy đủ chạy đêm.

Cờ mới của `qa-fast.mjs`: `--fast`, `--native` (bật phần native; mặc định bật khi diff chạm `apps/win`, `apps/mac`, crate mới), `--no-native`, `--gate=G4` (chạy bộ **đầy đủ** của cổng đó theo mục 7, thời gian theo mục 7.5, chỉ chạy đêm), `--platform=win|mac|auto`. Cờ cũ giữ nguyên (`qa-fast.mjs:10-18`).

### 9.3 Giới hạn tài nguyên

- `threads` lấy từ `JIN_MAX_THREADS` (`node ~/.claude/jin/scripts/limits.mjs`); đã có `--jobs` cho E2E (`qa-fast.mjs`, mặc định 3). E2E native mặc định `--jobs 2` (mỗi app instance ăn RAM + GPU).
- `cargo test`, `xcodebuild`, `cargo build` luôn có `-j` / `-jobs`. Không chạy 2 trình biên dịch lớn cùng lúc (build Win và build mac chạy ở 2 máy khác nhau, không vấn đề).
- Runner kiểm tải máy trước mỗi kịch bản (đọc CPU / RAM); > 90% thì chờ, không thử lại liên tục (hook `resource-guard`); `JIN_FORCE=1` chỉ khi chủ nhân cho phép.
- Soak chạy một mình; sampler + app ở priority thấp (BelowNormal / `nice 10`) như `docs/perf/README.md`.
- Quyền build / chạy test của agent trong dự án native (C31, chủ nhân chốt, ghi ở `.jin/config.json` key `build.agentBuild`, riêng dự án này): mọi WP agent tự build debug / QA, chạy `cargo test`, `xcodebuild` Debug và QA, `npm run qa` và E2E nhóm của WP mình, trong giới hạn 90% CPU / RAM. Bản phát hành (`npm run dist*`, Preview, stable, ký), soak 8 giờ, ma trận VM và `--os-input` không do agent chạy ban ngày. Agent không chạy test nặng ngoài các lệnh ghi trong WP (R3 Z2).

## 9A. Bổ sung từ Orca (O6, O14)

Nguồn ý tưởng: Orca (MIT), `.planning/research/orca/`; quyết định `DECISIONS.md` mục 2026-12-15, plan `.planning/PLAN-orca-ui.md`. Không lấy code, chỉ lấy cách đo và quy tắc.

- O6 checks: quy tắc phản hồi theo thời gian (dưới 100ms không hiện gì, dưới 1s chỉ disable, 1 đến 3s spinner, trên 3s nhãn theo bước, hoãn 200ms, giữ nguyên bề rộng) thành checklist QA + lint `scripts/lint-feedback.mjs` chạy trong `qa-fast` (WP-09.18, helper ở WP-04.16).
- O14 benches: 3 bench hiệu năng chạy ở mọi cổng từ G5, hồi quy vượt ngưỡng chặn cổng như lỗi chức năng (WP-09.19):
  - idle CPU: nhiều terminal ẩn, không output, CPU trung bình max theo baseline.
  - main-thread jank: số frame > 16ms khi cuộn, resize, gõ phím, event stream dày.
  - cold park: terminal ẩn lâu được giải phóng buffer render, giữ scrollback, mở lại không mất dòng, RAM giảm.
- Test cho SPEC-11 (ghép desktop): kịch bản 2 instance trên 1 máy (2 `CCM_DATA_DIR`) và kiểm role nằm ở WP-11.7, chạy trong cổng G10.

## 10. Gói việc WP-09.x

Quy ước cột và "xong khi" (R3 Z2, Z4, Z10): cột `máy` là `win`, `mac` hoặc `any`. "Xong khi" tách 2 dòng: **Agent tự kiểm** (unit, golden, typecheck, clippy, `cargo test -p`, `xcodebuild test` nhóm của WP, `--selftest` / `--dry` của script) và **Cổng kiểm** (chạy trên máy thật, E2E, soak, QA tay, duyệt ảnh). Lệnh build và `xcodebuild test` được agent tự chạy trong dự án này (C31, `.jin/config.json` key `build.agentBuild`). Kích thước: S (<= 2 ngày), M (3 đến 6 ngày), L (> 6 ngày, cố chia). Mọi WP: không comment trong code, `-j` theo giới hạn, cập nhật `.code_index/`. Cổng G0 đến G12 chạy bằng WP-09.17 (mục 7.6).

| id | phase | máy | tên | file chạm | bước | test | xong khi (agent / cổng) | phụ thuộc | size |
|---|---|---|---|---|---|---|---|---|---|
| 09.0 | P0 | any | Mốc E2E 4.1 (P0) | `scripts/e2e-baseline.mjs`, `docs/qa/native/e2e-baseline-4.1-{mac,win}.csv` | Điều kiện đầu vào: bản 4.1.0 cài sẵn từ Releases (chủ nhân cài, không build). Chạy toàn bộ 129 script CDP trên 4.1.0, mỗi script 3 lần, ghi pass / fail / flaky; tách `v103-polish` khỏi nhóm Disk; chạy trên cả Windows và mac. CSV có cột `script, run1, run2, run3, result, applies_embed, reason`, trong đó `applies_embed` = yes / no kèm lý do (Tauri-only như `desktop-only`, `csp`, `window-restore`, `v111q-launch-argv` và 6 script `CLASSIC_ONLY` là `no`; loại helper `cdp.cjs`, `run.cjs`, `ui-gen.cjs` khỏi mẫu số) | `node scripts/e2e-baseline.mjs --dry` liệt kê đủ 129 script; kiểm CSV có đúng cột trên | **Agent tự kiểm:** `--dry` liệt kê 129 script và CSV mẫu đúng cột `applies_embed`<br>**Cổng kiểm:** CSV `docs/qa/native/e2e-baseline-4.1-mac.csv` và `-win.csv` commit (chạy 1 đến 6,5 giờ / nền tảng, chủ nhân bật ban đêm); G1 và G3 so với mốc này | không | S |
| 09.1 | P1 | any | Khung `e2e-proto` + crate `e2e-host` (server WS dùng chung) + schema | `apps/core/crates/{e2e-proto,e2e-host}/*`, `layer-rules` | type `Cmd`, `Reply`, `NodeInfo`, mã lỗi; sinh `schema.json`; test an toàn (loopback, token, sandbox, một client) | `cargo test -p e2e-proto`; `cargo test -p layer-rules` | **Agent tự kiểm:** `cargo test --locked -j 4 -p e2e-proto -p e2e-host` xanh; `schema.json` commit và `git diff --exit-code` sạch; clippy sạch<br>**Cổng kiểm:** không có cổng riêng, tính vào G1 | WP-01.0 | S |
| 09.2 | P2 | any | Golden: export + lock + bless | `scripts/golden-export.mjs`, `apps/web/src/golden/golden.ts`, `core-vm/tests/{golden.rs,golden/golden.lock,CHANGES.tsv}` | helper ghi / kiểm; `--diff`, `--accept --reason`; `golden_lock`; bản `golden-bless` Rust; test seed `demo-fixture` | `cargo test -p core-vm --test golden`; `node scripts/golden-export.mjs --check`; chạy seed 2 lần rồi `diff` 2 file | **Agent tự kiểm:** đổi 1 case có lý do chạy hết quy trình mục 3.4; 2 lần seed ra cùng file; `cargo test --locked -j 4 -p core-vm --test golden` xanh<br>**Cổng kiểm:** không có cổng riêng, tính vào G2 | WP-02.6 | M |
| 09.3 | P2 | any | Runner Node + sandbox + client | `apps/e2e-native/{run.mjs,lib/*}`, `package.json` workspace | launch, sandbox, client WS, assert, báo cáo, `--list-skipped`, xoá ảnh tạm | `node --test apps/e2e-native/lib` (đơn vị); `node apps/e2e-native/run.mjs --stub --group sample` chạy kịch bản mẫu trên app giả (stub WS) | **Agent tự kiểm:** test đơn vị của `lib/*` xanh; kịch bản mẫu chạy được trên app giả (stub WS), báo cáo đủ cột, ảnh tạm bị xoá<br>**Cổng kiểm:** không có cổng riêng, tính vào G2 (khung runner) | WP-09.1 | M |
| 09.4 | P3 | win | Bridge adapter GPUI (Win) | `apps/win/src/e2e/*`, Kit `e2e::node` | Mở đầu bằng spike 1 ngày: xác nhận API input + chụp ảnh của GPUI ở bản pin (không có thì dùng `SendInput` + `Windows.Graphics.Capture`, chạy tuần tự). Rồi: server WS, registry paint, click / type / key / scroll, `metrics`, `window`, `app`; `ORRERY_E2E_NO_SINGLE`; thêm lệnh chung `vm`, `menu`, `status-item`, `answer`, `notify-log` (mục 4.2). Chủ duy nhất của adapter Win (SPEC-05 05.12 chỉ trỏ về WP này, Y11) | `node apps/e2e-native/run.mjs --platform win --group smoke` (5 kịch bản qua bridge trên app rỗng); `ids_coverage`; `cargo test --locked -j 4` phần `e2e::` trong `apps/win` | **Agent tự kiểm:** `cargo test --locked -j 4` phần `e2e::` trong `apps/win` xanh trên máy Windows (C31, agent tự build); `ids_coverage` chạy<br>**Cổng kiểm:** smoke 5 kịch bản xanh qua bridge trên app rỗng, build QA `cargo build --profile qa --features e2e` mở được | WP-09.1, WP-09.3, WP-05.3, WP-05.5, WP-04.8 | L |
| 09.5 | P3 | mac | Bridge adapter SwiftUI (mac) | `apps/mac/Sources/E2EBridge/*` | gọi `e2e-host` qua FFI, duyệt AX, event, chụp, `proc_pid_rusage`, `CVDisplayLink`; cài `vm`, `menu`, `status-item`, `answer`, `notify-log`. Chủ duy nhất của adapter mac (SPEC-06 06.16 chỉ trỏ về WP này, Y11) | `node apps/e2e-native/run.mjs --platform mac --group smoke` (5 kịch bản); `xcodebuild test -scheme Orrery -only-testing:E2EBridgeTests -jobs 4`; `ids_coverage` | **Agent tự kiểm:** `xcodebuild test` nhóm `E2EBridgeTests` xanh trên máy Mac (C31, agent tự build); `ids_coverage` chạy<br>**Cổng kiểm:** smoke 5 kịch bản xanh qua bridge trên app rỗng, cấu hình `QA` mở được | WP-09.1, WP-09.3, WP-06.1, WP-06.2, WP-04.10 | L |
| 09.6 | P5 | any | Terminal: `terminal.*` + parity | bridge cả 2 app, `apps/e2e-native/perf/term-parity.mjs` | lệnh `terminal.text`, `grid`, `feed` (pane fixture); script so; trang HTML 2 ảnh | `node apps/e2e-native/perf/term-parity.mjs --all` (30 fixture); `cargo test -p term-core` | **Agent tự kiểm:** `cargo test --locked -j 4 -p term-core` xanh; `term-parity.mjs --dry` liệt kê đủ 30 fixture<br>**Cổng kiểm:** 30 fixture chạy cả 2 app, báo cáo khớp trừ mục 5.3 | WP-09.4, WP-09.5, WP-03.3, WP-03.8, WP-03.12 | M |
| 09.7 | P3 | any | Snapshot: mac + Win + `ui-compare` | `apps/mac/Tests/.../Snapshots`, `apps/e2e-native/scenarios/shots`, `scripts/compare-shots.mjs`, `baseline-changes.tsv` | scene chung; ghi / so baseline; đọc `ui-compare.py` ghi ngưỡng; bảng swatch 22 theme; trang diff | `node scripts/compare-shots.mjs --self-test`; `node apps/e2e-native/run.mjs --group shots --platform auto` (3 theme x 1 scene mẫu) | **Agent tự kiểm:** `compare-shots.mjs --self-test` xanh (ảnh giống nhau PASS, ảnh lệch FAIL, ngưỡng đúng)<br>**Cổng kiểm:** 3 theme x 1 scene mẫu so được trên cả 2 nền tảng; quy trình cập nhật baseline chạy; ảnh baseline đầu tiên duyệt theo lô | WP-09.4, WP-09.5, WP-04.1, WP-04.8, WP-04.10 | M |
| 09.8a | P0 | any | Perf: sampler + soak rút gọn 1 giờ + report (baseline P0; chủ của việc đo RAM / CPU lần đầu ở P3, SPEC-05 05.14 và SPEC-06 06.17 chỉ gọi script này) | `apps/e2e-native/perf/{sampler,soak,report}.mjs`, helper `perf-probe` (`apps/core/crates/perf-probe`), `docs/perf/native/` | sampler CSV 2 OS (Windows `typeperf` / PowerShell, mac `ps` + `proc_pid_rusage`; ưu tiên `perf-probe` Rust); `soak.mjs --hours 1 --target <tauri, win hoặc mac>`; `report.mjs` HTML; không chờ runner WP-09.3 (dùng `apps/shell/e2e/cdp.cjs` có sẵn) | `cargo test -p perf-probe`; `node apps/e2e-native/perf/soak.mjs --hours 1 --target tauri --exe <bản 4.1.x đã cài>` ra CSV + HTML | **Agent tự kiểm:** `cargo test --locked -j 4 -p perf-probe` xanh; `report.mjs` dựng được HTML từ CSV mẫu<br>**Cổng kiểm:** soak 1 giờ trên bản Tauri 4.1.x hiện tại ra CSV + HTML trên Windows và mac (bản 4.1.x do chủ nhân cài sẵn, chạy ban đêm); số host nhàn ghi vào `docs/perf/native/` | không | M |
| 09.8b | P5 | any | Perf: soak 8 giờ 2 lượt Q / R + `soak-print` + 6 điều kiện pass (chủ soak đầy đủ; SPEC-03 03.13 và WP-08.P5.18 chỉ chạy script này với nhóm của mình) | `apps/e2e-native/perf/{soak,soak-print,report}.mjs`, `docs/perf/native/` | `soak.mjs` 8 giờ 6 pane (mục 6.4); `soak-print.mjs --rate=<n>`; lượt Q dùng build QA (chấm A1, `latency.key`, nội dung pane), lượt R dùng bản release không bridge (chấm A, CPU, dốc, crash); `report.mjs` chấm 6 điều kiện | `node apps/e2e-native/perf/soak-print.mjs --rate=1000 --selftest`; `node apps/e2e-native/perf/report.mjs --check <csv mẫu>` (6 điều kiện) | **Agent tự kiểm:** `soak-print.mjs --selftest` và `report.mjs --check` trên CSV mẫu xanh (đúng 6 điều kiện, đúng ngưỡng mục 6.1)<br>**Cổng kiểm:** 2 lượt x 8 giờ x 2 nền tảng do chủ nhân bật ban đêm (`gate.mjs G5 --part night`), kết quả vào `docs/qa/native/gates/G5-<ngày>.md`; lặp ở G12 | WP-09.8a, WP-09.3, WP-09.4, WP-09.5 | L |
| 09.9 | P0 | any | Baseline Tauri + adapter CDP (dời vào P0) | `apps/e2e-native/adapters/tauri-cdp.mjs`, `docs/perf/native/baseline-4.1-<os>.{csv,json}` | cài subset lệnh trên CDP; chạy kịch bản C15 trên 4.1.x Windows + mac; điền số vào bảng mục 6.5 và 6.6 (thay số ước) | `node apps/e2e-native/adapters/tauri-cdp.mjs --self-test` (đối chiếu lệnh subset với `apps/shell/e2e/cdp.cjs`) | **Agent tự kiểm:** `--self-test` xanh trên app Tauri 4.1.x mở sẵn (kiểm cú pháp lệnh, không cần soak)<br>**Cổng kiểm:** `docs/perf/native/baseline-4.1-<os>.csv` + `.json` commit cho Windows và mac; SPEC-09 mục 6.5 điền số thật (thay bảng ước ở `BACKLOG-native-ui.md`); G0 đóng được | WP-09.8a | M |
| 09.10 | P5 | any | Latency + throughput + startup | `apps/e2e-native/perf/{latency,throughput,startup}.mjs`, hook frame trong 2 renderer | `latency.key` (hook present); đối chiếu PresentMon / Instruments; throughput 100 MB; startup lạnh / ấm | `node apps/e2e-native/perf/latency.mjs --selftest`; `throughput.mjs --selftest`; `startup.mjs --selftest` | **Agent tự kiểm:** 3 script `--selftest` xanh trên CSV mẫu<br>**Cổng kiểm:** số p50 / p95 / p99 ra CSV trên spike S1, S2 (máy Windows và Mac) | WP-09.4, WP-09.5, WP-03.10W-a, WP-03.10M-a | M |
| 09.11 | P3 | any | Bảng chuyển E2E + bộ smoke G3 | `docs/qa/native/e2e-map.md`, `scripts/e2e-coverage.mjs`, `scripts/parity-ids-check.mjs`, `scenarios/shell/*`, `scenarios/mcp/tools-matrix.e2e.mjs`, `scenarios/remote/host-real.e2e.mjs`, `scenarios/telegram/*`, `scenarios/toast/*`, `apps/e2e-native/fixtures/{phone,telegram}.mjs`, `scripts/qa-remote.mjs` | đọc 129 script, gán nhóm, lập bảng đủ; script kiểm đủ dòng; kịch bản smoke khung (mở app, tray, menu, deep link, single instance); `qa-remote.mjs` viết lại + `remote-host-real` + fixture `phone`, `telegram` (mục 4.6, 4.10); `e2e-coverage.mjs` ánh xạ id parity sang tên kịch bản (mục 4.8); `parity-ids-check.mjs` (mục 7.4); `mcp-tools-matrix` 25 tool; CSV `applies_embed` đọc từ WP-09.0 | `node scripts/e2e-coverage.mjs`; `node scripts/parity-ids-check.mjs`; `node scripts/qa-remote.mjs --selftest` (0 test khớp = FAIL) | **Agent tự kiểm:** `e2e-coverage.mjs` và `parity-ids-check.mjs` xanh trên bảng hiện có; `qa-remote.mjs --selftest` fail đúng khi 0 test khớp<br>**Cổng kiểm:** bảng đủ dòng; smoke xanh 2 nền tảng; `remote-host-real`, `mcp-tools-matrix` (25 tool), `qa-remote.mjs` xanh trên app native (cần build QA, theo agentBuild) | WP-09.3, WP-09.4, WP-09.5, WP-01.7 | L |
| 09.12 | P4 | any | Checklist QA + quy trình dogfood | `.planning/native-ui/qa/*.md`, hướng dẫn `bug_pool` | checklist Monitor đầy đủ; khuôn cho nhóm khác; metrics Preview (công tắc) | `node scripts/parity-ids-check.mjs` (không id QA trùng, đủ khuôn) | **Agent tự kiểm:** `parity-ids-check.mjs` không báo trùng id `QA-MON-*`, `QA8A-*`, `QA8B-*`<br>**Cổng kiểm:** chủ nhân chạy checklist Monitor ở G4 (`gate.mjs G4 --part manual`) | không | S |
| 09.13 | P3 | any | `qa-fast` native + map | `scripts/qa-fast.mjs`, `scripts/qa-native-map.json`, `scripts/jin-scripts.json` | đọc map; cờ `--native --gate --platform`; chạy `cargo`, `xcodebuild`, runner; thông báo tài nguyên | `npm run qa -- --dry` trên 5 diff mẫu | **Agent tự kiểm:** `npm run qa -- --dry` in đúng kế hoạch cho 5 diff mẫu (golden, hợp đồng, Win, mac, token)<br>**Cổng kiểm:** không có cổng riêng, tính vào G3 | WP-09.2, WP-09.3 | M |
| 09.14 | P3 | any | Lint + kiểm bảo mật | `scripts/{lint-test-ids,check-no-bridge}.mjs`, `layer-rules` thêm kiểm feature `e2e` | quét thiếu id; quét nhị phân release (chỉ bản kênh `preview` / `stable`, không quét bản QA); kiểm `default` features | `node scripts/lint-test-ids.mjs`; `node scripts/check-no-bridge.mjs <bản có bridge cố ý>` phải FAIL; `cargo test -p layer-rules` | **Agent tự kiểm:** `check-no-bridge.mjs` fail khi cố ý thêm bridge vào bản mẫu, pass trên bản sạch; `cargo test --locked -j 4 -p layer-rules` xanh<br>**Cổng kiểm:** không có cổng riêng, tính vào G3; chạy lại ở G12 trên bản release thật | WP-09.4, WP-09.5 | S |
| 09.15 | P12 | any | Cổng G12 | `apps/e2e-native/scenarios/migrate/*`, `docs/qa/native/g12.md` | kịch bản migrate từ `seed prefs` 4.1.x và 4.2.x; checklist cuối; soak 8 giờ x 2 lượt (Q, R) x 2 nền tảng | `node scripts/gate.mjs G12 --part fast` | **Agent tự kiểm:** `node scripts/gate.mjs G12 --part fast` OK<br>**Cổng kiểm:** G12 theo PLAN mục 6: chủ nhân chạy `--part night` và `--part manual` trên Windows, Mac, 3 VM; kết quả `docs/qa/native/gates/G12-<ngày>.md` | WP-09.8b, WP-09.11, WP-09.14, WP-09.16, WP-09.17 | M |
| 09.16 | P1 | any | Ma trận instance, prefs, dữ liệu chéo kênh D5 / D8 / D12 | `scripts/instance-matrix.mjs`, `core-prefs/tests/*`, `core-pty/tests/stdin_eof_closes_all_sessions.rs` | mục 7.1, 7.2, 7.2a; test PTY đóng cùng app (chốt C10/C22); test vault chỉ gọi WP-01.V (mục 7.3), không có bước riêng | `cargo test -p core-pty stdin_eof_closes_all_sessions`; `cargo test -p core-prefs`; `node scripts/instance-matrix.mjs --dry` | **Agent tự kiểm:** `cargo test --locked -j 4 -p core-pty -p core-prefs` xanh; `instance-matrix.mjs --dry` in đúng 4 bản x thứ tự mở x kiểu mở<br>**Cổng kiểm:** ma trận xanh trên VM (Windows 10 không WebView2, macOS 14, macOS 15); kill -9 prefs xanh | WP-10.1, WP-01.V, WP-01.17 | M |
| 09.17 | P0 | any | Chạy cổng: `scripts/gate.mjs <G>` + `docs/qa/native/gates.json` + lưu kết quả (R3 Z7) | `scripts/gate.mjs`, `scripts/gate.test.mjs`, `docs/qa/native/gates.json`, `docs/qa/native/gates/` | 1. Schema `gates.json`: mỗi cổng G0 đến G12 có `owner`, `machine`, `parts` (`fast`, `night`, `manual`: danh sách `{cmd, threshold}`), `out`. 2. `gate.mjs G<n>` với cờ `--part` (fast, night hoặc manual), `--os` (win hoặc mac), `--dry` đọc file, kiểm tải máy (hook `resource-guard`), chạy lần lượt, ghi `docs/qa/native/gates/G<n>-<ngày>.md` (mỗi nền tảng một mục) và `.csv` (lệnh, exit code, số test, thời gian, link ảnh diff), in OK / FAIL. 3. `--part manual` in checklist QA tay và chờ chủ nhân ký bằng dòng `OK <tên> <ngày>` trong file kết quả. 4. Bảng mục 7.6 là nguồn của `gates.json` | `node --test scripts/gate.test.mjs`; `node scripts/gate.mjs G0 --dry` | **Agent tự kiểm:** `gate.test.mjs` xanh (đọc `gates.json`, chạy lệnh giả, ghi file kết quả, exit code đúng); `gate.mjs G<n> --dry` in đúng danh sách lệnh của mục 7.6 cho G0 đến G12<br>**Cổng kiểm:** chạy thật `gate.mjs G0` trên 2 nền tảng ra `docs/qa/native/gates/G0-<ngày>.md` | không | M |
| 09.18 | P4 | any | Checklist QA phản hồi theo thời gian (O6) + lint | `.planning/native-ui/qa/feedback-timing.md`, nối `scripts/lint-feedback.mjs` vào `scripts/qa-fast.mjs` | 1. Checklist cho mỗi màn có thao tác chậm: dưới 100ms không hiện gì, dưới 1s chỉ disable, 1 đến 3s spinner, trên 3s nhãn theo bước, hoãn 200ms, giữ nguyên bề rộng. 2. `qa-fast` chạy `lint-feedback.mjs` khi diff chạm `features/` | `node --test scripts/lint-feedback.test.mjs` (file vi phạm mẫu bị bắt, file đúng chuẩn qua) | **Agent tự kiểm:** `node --test scripts/lint-feedback.test.mjs` xanh; `npm run qa -- --dry` liệt kê lint mới<br>**Cổng kiểm:** chủ nhân tick checklist ở G4 | WP-04.16, WP-09.12, WP-09.13 | S |
| 09.19 | P5 | any | Bench hiệu năng kiểu Orca: idle CPU, main-thread jank, cold park terminal ẩn (O14; ý tưởng từ Orca, MIT) | `apps/e2e-native/perf/{idle-cpu,jank,cold-park}.mjs`, `docs/perf/native/baseline-*.csv`, `docs/qa/native/gates.json` (thêm `perf` vào G5 trở đi) | 1. `idle-cpu`: app mở 10 pane terminal ẩn + 1 hiện, đo CPU trung bình 5 phút khi không có output, ngưỡng ghi trong baseline. 2. `jank`: đếm frame trên main thread > 16ms khi cuộn list 1000 hàng, resize, gõ phím, event stream 200 event/s. 3. `cold-park`: terminal ẩn quá N phút giải phóng buffer render, giữ scrollback; kiểm RAM giảm và mở lại không mất dòng. 4. Hồi quy vượt ngưỡng là lỗi chặn cổng như lỗi chức năng (EXECUTION mục 0) | chạy `node apps/e2e-native/perf/idle-cpu.mjs --dry` ra danh sách; so baseline trước / sau; fixture cold-park 50k dòng | **Agent tự kiểm:** 3 script chạy `--dry` xanh, ghi được CSV; giới hạn 90% CPU / RAM khi chạy<br>**Cổng kiểm:** chạy thật trên cả 2 nền tảng, số đo vào `docs/perf/native/`; vượt ngưỡng thì chặn G5 | WP-09.8a, WP-09.10 | M |

Thứ tự đề xuất: **09.0, 09.8a, 09.9, 09.17 ở P0** (baseline, sampler và lệnh chạy cổng có trước mọi spike, X8), 09.1, 09.16 (P1, trước 4.2.0), 09.2, 09.3 (P2, đi cùng G2), 09.4, 09.5, 09.7, 09.11, 09.13, 09.14 (P3, trước G3), 09.12 (P4, trước G4), 09.6, 09.8b, 09.10 (P5, trước G5), 09.15 (P12).

## 11. Rủi ro

| Rủi ro | Mức | Giảm |
|---|---|---|
| GPUI không có API đưa event giả / chụp cửa sổ dễ dùng; chưa kiểm | Cao | 09.4 mở đầu bằng spike 1 ngày: nếu không có thì dùng `SendInput` + `Windows.Graphics.Capture` (cần cửa sổ foreground, chạy tuần tự) |
| Cây accessibility SwiftUI thiếu node hoặc thay đổi theo bản macOS | TB | quy ước id + `accessibilityElement(children: .contain)`; test `ids_coverage` bắt sớm; dự phòng đăng ký node qua model riêng |
| Số `latency.key` đo trong app thấp hơn thực tế | TB | đối chiếu PresentMon / Instruments mỗi cổng; ghi chênh |
| E2E flaky (focus, thời gian) | TB | `waitFor` thay `sleep`; `--retry 1` chỉ để báo; `flaky.lock` theo ratchet (số flaky chỉ giảm); kịch bản flaky 2 lần liên tiếp vào danh sách cách ly hạn 14 ngày; tỉ lệ flaky nhóm > 2% thì chặn cổng; kịch bản > 60 s phải tách (R1B-23) |
| Ảnh baseline làm repo phình | TB | ngưỡng 30 MB, LFS hoặc kho ngoài (Q3); chỉ lưu ảnh nén |
| Soak 8 giờ chiếm máy chủ nhân | TB | chạy ban đêm; sampler priority thấp; bản rút gọn 1 giờ cho cổng thường |
| Bridge lọt vào bản phát hành | Cao | feature riêng, `check-no-bridge.mjs`, kiểm trong quy trình release (SPEC-10) |
| Golden đổi lén làm parity mất | Cao | `golden.lock` + `CHANGES.tsv` + review bắt buộc |
| `qa-remote.mjs` cũ báo xanh khi 0 test khớp, peer giả không chạm host (R2B-01) | Cao | Viết lại mục 4.10: 0 test khớp = FAIL, ratchet `qa-remote.min.json`, kịch bản `remote-host-real` |
| Soak G5 / G12 bản release không có bridge nên không chấm A1, `latency.key`, nội dung pane (R2B-02) | Cao | 2 lượt Q và R (mục 6.4) |
| 129 E2E cũ chuyển không hết, mất độ phủ | Cao | bảng 4.8 + `e2e-coverage.mjs` fail khi thiếu dòng; chặn G4 đến G11 nếu nhóm thiếu kịch bản |
| `perf-bench.mjs` mất (1.2): không có công cụ cũ để đối chiếu | TB | 09.8a viết lại, 09.9 chạy cả bản Tauri bằng công cụ mới, nên số cũ chỉ tham khảo |
| `cargo test` Win phụ thuộc GPU / DirectX khi `#[gpui::test]` | TB | tách logic vào `core-vm`; chỉ test view cần GPU chạy trên máy |

## 12. Câu hỏi mở

| # | Câu hỏi | Đề xuất |
|---|---|---|
| Q1 | **ĐÃ CHỐT (C11, R3).** Ngưỡng C15 theo định nghĩa mục 6.1: A (host + UI) ≤ 350 MB, A1 (UI) ≤ 250 MB; webview con tính riêng (số B) | Đề xuất 350 / 250; chốt lại sau số host nhàn đo ở P0 |
| Q2 | Chủ nhân chốt danh sách 3 theme cũ chụp mẫu | 1 sáng, 1 tối, 1 nhiều màu; chờ SPEC-04 chốt id |
| Q3 | Ảnh baseline lưu trong repo, LFS hay ngoài repo | Trong repo tới 30 MB, quá thì LFS |
| Q4 | Thời gian mở app: ngưỡng cho lần lạnh hay ấm | Cả hai đo; ngưỡng 1,5 s cho lạnh |
| Q5 | RAM webview con (Browser pane, webview fallback; preview và treemap đã native, C3, C9) khi đang mở | Không cộng vào A, A1; ghi riêng `webview_private_mb` (số B), kịch bản "dùng thật" ở G5 đo cả B |
| Q6 | `cargo test` của `apps/win` có chạy được trên CI Windows | Chưa kiểm; mặc định chỉ build trên CI (C16) |
| Q7 | Cho phép E2E (chỉ cấu hình QA) gõ chữ / phím vào pane Claude Code / Codex thật? Nếu có, ghi 1 dòng mục kiểm thử vào `docs/core-principle.md` trước (R2A-29, câu C2 của R2A) | Không; E2E chỉ gõ vào pane `fixture` và pane shell |
| Q8 | Có dùng XCUITest cho cái bridge không làm được (menu bar hệ thống, quyền notification) | Chỉ khi 09.5 chứng minh bridge không với tới; mặc định không |
| Q9 | Quy mô dogfood Preview gửi metrics | Chỉ máy chủ nhân, local, công tắc tắt mặc định |
| Q10 | **ĐÃ CHỐT (C20, R3).** Lúc nào được chạy E2E phím OS thật (`--os-input`) và soak 8 giờ | Theo lịch đêm (máy bật, không dùng), tự dừng khi có input của user; không chạy ban ngày |
| Q11 | ~~`CCM_PTY_GRACE`~~ Đã chốt C10/C22: không giữ session; crash hay buộc thoát thì PTY đóng cùng app | khôi phục bằng `--resume` |
| Q12 | **ĐÃ CHỐT (C29, R3): có đủ.** Máy chạy đêm Windows + Mac, VM sạch (Windows 10 không WebView2, macOS 14, macOS 15) và 1 điện thoại cắm máy cho `qa-remote --real-phone` có sẵn không? Phần nào không có thì thay bằng QA tay ở cổng nào | Giả định có Windows + Mac chạy đêm, VM tự dựng; điện thoại thật chỉ QA tay ở G10, G12 |
| Q13 | **ĐÃ CHỐT (C23, R3).** Preview crash rồi mở bản chính (hoặc ngược lại): đóng hết terminal cũ, khôi phục bằng `--resume` | Không gắn chéo kênh; không có yêu cầu giao thức PTY chung giữa Preview và bản chính |
| Q14 | **ĐÃ CHỐT (C24, R3).** Share mode trên native giữ đúng 4.1.x hay mở rộng che board, popover quota, Inbox | Giữ 4.1.x (QA-MON-10), mở rộng làm sau |

## Lịch sử sửa

- R1, 09/12/2026: áp X1 (mục 4.2 lệnh `app crash`, mục 4.9, G1 `stdin_eof_keeps_session`, spike S8 ở G0), X3 (T14, G4 `qa-remote` và `mcp-tools-matrix` từ G4), X7 (T11, mục 6.1, 6.6, soak điều kiện 1, Q1, Q5), X8 (WP-09.0, 09.8 / 09.9 dời P0, thứ tự mục 10), X10 (mục 4.4, 7.1, WP-09.16), X12 (mục 7.3), X13 (T12, G1 mốc, G3 chạy lại CDP trên embed, mục 5.3 bỏ so pixel với web), X14 (mục 3.1 mục 6 đến 9), X15 (mục 4.6, 7.2), X16 (T13, mục 4.2, 4.4, 4.4a, Q10), X20 (QA-MON-10, `share-mode` chuyển G4), X24 (mục 7.4, WP-09.11), X26 (số liệu chuẩn mục 1.1, 22 theme, 190 key); R1A-07, R1A-08, R1A-10, R1A-11, R1A-29, R1A-36 (đường dẫn Swift trong mục 4.1), R1B-02, R1B-04, R1B-06, R1B-07, R1B-08, R1B-10, R1B-14, R1B-15, R1B-16, R1B-17, R1B-18, R1B-19, R1B-22, R1B-23, R1B-26, R1B-27, R1B-29, R1B-31, R1B-32; R1C T7, T8. Chi tiết: `reviews/R1-applied-C.md`.
- R2, 09/12/2026: áp Y8 (mục 4.10 `qa-remote` viết lại, fixture `phone`, 0 test khớp = FAIL, bản điện thoại thật theo câu `machines`), Y9 (mục 6.4, 6.2, 6.7, G5, G12: soak 2 lượt Q / R), Y10 (mục 4.9, T14, G3 đến G12: `mcp-tools-matrix` 25 tool từ G3), Y13 (mục 3.1 bước 7, 8, 8a: `source: handwritten`, cố định TZ / now / locale), Y14 (T16, mục 4.3, 4.8, 4.9: cột Kiểm là tên kịch bản `e2e/<nhóm>/<tên>`, `e2e-coverage.mjs` ánh xạ id parity), Y15 (T15, mục 2, 7.5, 9.3: bộ nhanh ≤ 10 phút, bộ đầy đủ đêm, bảng thời gian theo cổng), Y16 (mục 7.2a: test D5, D8, D12), Y11 (QA-MON giữ ở SPEC-09, 08a đổi tiền tố `QA8A-`; lệnh chung `vm`, `menu`, `status-item`, `answer`, `notify-log` mục 4.2; tên cấu hình `QA` mục 4.1; WP-09.4, 09.5, 09.8, 09.16 là chủ, bỏ trùng với SPEC-05 / 06 / 01), Y2 (`pty-session.json`), Y12 (`rev` theo key, panic hook `try_lock`); R2B-01, 03, 04, 05, 06, 07, 08, 09, 10, 11, 13, 14, 15, 16, 17, 18, 19, 20, 21; R2A-10 (`secretMask` ở `ui-base`), R2A-13, R2A-16 (đường dẫn `src/features/`), R2A-17, R2A-25, R2A-26, R2A-28, R2A-29. Chi tiết: `reviews/R2-applied-C.md`.
- R3, 09/12/2026: áp Z2 (mục 9.3 thay luật build bằng **[chờ chủ nhân: agentBuild]**; "Xong khi" tách Agent tự kiểm / Cổng kiểm), Z3 (bản gộp cũ tách thành WP-09.8a P0 baseline + sampler + soak 1 giờ và WP-09.8b soak 8 giờ 2 lượt Q / R; chủ duy nhất của soak và baseline), Z4 (bảng mục 10 đủ cột chuẩn, thêm cột test), Z5 (D1 đến D25; mục 4.5 tên build QA `--profile qa --features e2e` với `ORRERY_CHANNEL=qa` và lưu ý `compile_error!` không chặn bản QA; `bridgeAgent` thành `e2eAgent`; cột `applies_embed` của CSV WP-09.0), Z6 (WP-09.8a không phụ thuộc WP-09.3 và WP-03.13), Z7 (WP-09.17 `scripts/gate.mjs` + `docs/qa/native/gates.json` + lưu `docs/qa/native/gates/<G>-<ngày>.md`; mục 7.6 bảng G0 đến G12: ai chạy, máy, lệnh, ngưỡng, nơi lưu), Z9 (WP-09.0, 09.4, 09.8, 09.9, 09.16), Z10 (`snapshotApprove`, `gateSplit`). Chi tiết: `reviews/R3-applied-C.md`.
- Áp trả lời R3, 09/12/2026: C6 (lệnh bridge `toast-reply`, kịch bản `toast-reply`, `toast-reply-closed`, `toast-reply-nolog`), C20 (`--os-input` theo lịch đêm), C31 (mục 9.3: agent tự build, bỏ nhãn chờ), C32 (mục 5.5, duyệt ảnh từng màn), C13 (dừng Preview sau G5, mục 8.2, instance matrix), C3, C9 (preview, treemap native, số B chỉ còn Browser pane + fallback), C11, C23, C24, C25, C29, C30, C34; C10 / C22 giữ nhãn chờ ở `CCM_PTY_GRACE`. Chi tiết: `reviews/ANSWERS-applied-C.md`.
- Chốt C10/C22, 09/12/2026: không giữ terminal khi crash lẫn buộc thoát, bỏ chế độ giữ session (`reviews/ANSWERS-R3.md` mục "Chốt C10 / C22", chi tiết `reviews/C10-C22-applied.md"): lệnh bridge `app crash`, `shell-crash-recover`, G0 (S1 đến S7, 7 spike), G1 L0 `stdin_eof_closes_all_sessions` + `no_orphan_after_host_kill`, mục 7.1 ma trận instance, bảng ai chạy cổng G0, WP-09.16, Q11.
