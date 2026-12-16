# lookup-native: việc -> chỗ bắt đầu (native UI, plan `.planning/native-ui/`)

Path tính từ gốc repo. Chi tiết từng crate ở file module cùng tên.

| Việc | Bắt đầu ở |
|---|---|
| Font native (19 họ TTF, manifest, chọn UI / code font, nạp CoreText / GPUI) | `scripts/gen-fonts-native.mjs`, `assets/fonts/manifest.json`, `apps/core/crates/core-vm/src/fonts.rs`, `apps/win/src/ui/fonts.rs`, `apps/mac/Sources/OrreryUI/Fonts/FontRegistry.swift` (`fonts.md`) |
| Kênh typed, Registry, Legacy | `apps/core/crates/ui-api/src/lib.rs` (`ui-api.md`); type TS sinh `scripts/ts-gen.mjs` -> `packages/shared/src/gen/` |
| Prefs `ccm.*` (prefs.json, merge, tombstone) | `apps/core/crates/core-prefs/src/store/mod.rs::Prefs`, vỏ `apps/shell/src/prefs.rs::dispatch` (`core-prefs.md`) |
| Giao thức PTY, OscScanner, ServerMsg | `apps/core/crates/term-proto/src/osc.rs`, `message.rs`, `control.rs` (`term-proto.md`) |
| Model terminal headless, LineCounted, snapshot | `apps/core/crates/term-core/src/model.rs`, `line_counted.rs`, `snapshot.rs`, `dump.rs` (`term-core.md`) |
| Typed token / variant / `ThemeId` / `ThemeStore` (WP-04.3) | `ui-base/src/theme/generated.rs` (sinh bởi `scripts/gen-theme-native.mjs`), win `ui/theme.rs`, mac `OrreryUI/Theme/ThemeStore.swift` |
| Theme runtime native, contrast | `apps/core/crates/ui-base/src/theme/resolve.rs::resolve` (`ui-base-theme.md`); token web -> JSON `tokens-export.md` |
| Palette terminal (xterm 256, minimum_contrast) | `apps/core/crates/ui-base/src/term_palette/mod.rs::TermPalette` (`ui-base-term-palette.md`) |
| i18n native (t!, tn!, Catalog) | `apps/core/crates/ui-base/src/i18n/catalog.rs::Catalog`; export + golden `scripts/i18n-export.mjs`; chuỗi cứng `scripts/lint-ui-strings.mjs` |
| i18n chuỗi host (tray / menu, hậu tố mac / win) | `apps/core/crates/ui-base/src/i18n/host.rs::host_t` |
| E2E bridge (giao thức, server WS loopback) | `apps/core/crates/e2e-proto/src/lib.rs`, `apps/core/crates/e2e-host/src/lib.rs` |
| E2E adapter mac (AX tree, event, chụp, metrics, 5 lệnh chung, FFI `e2e_start`) | `apps/mac/Sources/E2EBridge/E2ERouter.swift`, `E2ETree.swift`, `E2EUI.swift`, `apps/core/crates/ffi-swift/src/e2e.rs` (`mac-e2e.md`) |
| E2E runner Node, stub app, perf | `apps/e2e-native/run.mjs`, `apps/e2e-native/lib/client.mjs`, `apps/e2e-native/lib/stub.mjs::startStub`, `apps/e2e-native/perf/` |
| Mốc E2E 4.1 (3 lượt, CSV) | `scripts/e2e-baseline.mjs::runOnce`, `sweepLeaks`, `e2eOwned`; kết quả `docs/qa/native/e2e-baseline-4.1-mac.csv` |
| `qa` native: map file đổi -> cargo / swift / gradle / golden / arch | `scripts/qa-native-map.json` (bảng), `scripts/qa-native-map.mjs::planNative`, nối ở `scripts/qa-fast.mjs` (`--no-native`, `--platform=`); test `qa-native-map.test.mjs` |
| Danh tính kênh (`Channel`), autostart (LaunchAgent / Run value), version chung, kiểm đường dẫn exe ngoài `ccm/` | `apps/core/crates/host-core/src/{channel,autostart}.rs`, `scripts/version.mjs`, `scripts/external-paths-check.mjs`, `apps/mac/project.yml` (`host-core-identity.md`) |
| Ma trận single instance chéo kênh, D12 quét exe tuyệt đối | `scripts/instance-matrix.mjs` (`buildMatrix`, `scanAbsExe`, `--dry`, `--scan`) |
| Chọn WP kế, luật tầng native, cổng G | `scripts/wp-next.mjs`, `scripts/native-arch-check.mjs`, `.planning/native-ui/EXECUTION.md` |
| Link terminal (file / URL / OSC 8), copy nối dòng wrap | `apps/core/crates/term-core/src/links/mod.rs`, `apps/core/crates/term-core/src/copy.rs` (`term-core-features.md`) |
| Quét lỗi terminal, tìm trong pane (huỷ, chia lát 2 ms) | `apps/core/crates/term-core/src/problems/mod.rs`, `apps/core/crates/term-core/src/search/mod.rs` (`term-core-features.md`) |
| Shell marks OSC 633, bookmark, lịch sử lệnh, prompt output cho agent | `apps/core/crates/term-core/src/marks/pane.rs::ShellMarks`, `apps/core/crates/term-core/src/bookmarks.rs`, `apps/core/crates/term-core/src/history.rs` (`term-core-marks.md`) |
| Kênh typed files / tools (desk) | `apps/core/crates/ui-api/src/files/mod.rs`, `apps/core/crates/ui-api/src/tools/mod.rs` (`ui-api.md`) |
| Kênh typed git / GitHub / worktree | `apps/core/crates/ui-api/src/git/mod.rs`, `apps/core/crates/ui-api/src/worktree/mod.rs` (`ui-api-git.md`) |
| Khung app mac SwiftUI, kit OrreryUI, nguồn WS dev | `apps/mac/Package.swift`, `apps/mac/Sources/OrreryUI/Kit/`, `apps/mac/Sources/OrreryBridge/SessionSource.swift` (`mac.md`) |
| Khung app Windows GPUI, kit `ui/kit`, nguồn WS dev / fixture | `apps/win/src/window/main_win.rs`, `apps/win/src/ui/kit/mod.rs`, `apps/win/src/vm/source.rs` (`win.md`) |
| Monitor state thuần, seq gate, flush, pump trong process | `apps/core/crates/core-vm/src/state.rs::MonitorState::apply`, `apps/core/crates/core-vm/src/client.rs::Client`, `apps/core/crates/host-core/src/monitor/pump.rs::Pump` (`core-vm-feedback.md`) |
| Diff parse / blocks / split, commit graph view-model | `apps/core/crates/core-vm/src/diff/parse.rs::parse_unified_diff`, `apps/core/crates/core-vm/src/diff/split.rs::split_model`, `apps/core/crates/core-vm/src/graph.rs::extend_graph` (`core-vm-feedback.md`) |
| i18n chuỗi host (tray / menu / dialog), `HostL10n` mac | `apps/core/crates/host-core/src/{strings.rs,text/desk.rs}`, `ffi-swift/src/i18n.rs`, `apps/mac/Sources/OrreryUI/L10n/HostL10n.swift` (`host-core-i18n.md`, `mac-i18n.md`) |
| Kit Windows nhóm 1 (Button, Input, Textarea, Select, Toggle, Segmented, Chip, Tooltip, Dialog, Sheet, Popover, Menu, Toast, Banner, Empty), id E2E, audit gpui-component | `apps/win/src/ui/kit/{button,select,dialog,overlay,menu_model,toast}.rs`, `e2e.rs::e2e_id` (`native-win.md`) |
| Kit mac QR / Markdown / Chart (`kit_geom.rs` FFI), shape theo theme, zoom chung | `apps/core/crates/ffi-swift/src/{kit_geom,shell}.rs`, `apps/mac/Sources/OrreryUI/Kit/{QR,Markdown,Chart,ChartSmall}.swift`, `Theme/{Shape,ShadowCss,ZoomStore}.swift` (`mac-kit-widgets.md`, `mac-appearance.md`) |
| Diff inline / split mac | `mac-git-diff.md` |
| Code view / minimap / syntax mac (`syntax_spans`, `SyntaxHighlighter`) | `ffi-swift/src/syntax.rs`, `mac/Sources/OrreryUI/{Kit/CodeView,Kit/Minimap,Syntax/CodeSyntax}.swift` (`mac-syntax.md`) |
| Bridge E2E adapter GPUI (server WS `e2e-host`, registry `mark`, click / type / key / scroll, metrics, screenshot, `vm`, `status-item`, `answer`, `notify-log`) | `apps/win/src/e2e/{bridge,exec,registry,mark,query,slices,probe}.rs` (`win-e2e.md`) |
| Tô cú pháp tree-sitter (17 ngôn ngữ, span tăng dần, ngưỡng FPN-011) | `apps/core/crates/core-syntax/src/lib.rs::highlight`, `engine.rs::Highlighter` (`core-syntax.md`) |
| List lớn mac (NSTableView / NSOutlineView bọc, ngưỡng 2 000, nối Files / Disk / History / LogList), update-event đẩy Swift | `apps/mac/Sources/OrreryUI/Kit/{KitTable,KitTableCore,KitOutline,KitBigList}.swift`, `apps/core/crates/ffi-swift/src/event_tap.rs` (`mac-lists.md`) |
| Board Monitor mac (thẻ, monogram, Done, jump) | `apps/mac/Sources/FeatureOrbit/{Model/BoardCardInfo,Views/BoardCardParts}.swift` (`mac-monitor-board.md`) |
| Inbox mac phím J/K/E/S, snooze, Esc toast (P4.14) | `mac/Sources/FeatureInbox/Views/InboxView.swift` (`native-toasts.md`) |
| Rail + footer mac (P4.12-13) | `mac/Sources/FeatureRail`, `Router/Shell` (`mac-rail-shell.md`) |

| Terminal mac vẽ SwiftTerm, byte C ABI thẳng IO thread, theme / font (WP-03.10M-a) | `apps/mac/Sources/FeatureTerminal/{PaneFeed,TermTheme,HubTerminalView}.swift`, `OrreryBridge/HotBytes.swift` (`mac-core.md`) |
| Canvas workspace mac: cây layout, stage 1 / 2 / lưới, divider, group frame, drag + compass, layout menu (P5.12) | `apps/mac/Sources/FeatureWorkspace/Views/Canvas/WorkspaceCanvas.swift`, `Model/WorkspaceLayout+Tree.swift`, `apps/core/crates/ffi-swift/src/{ws_geom,ws_drag}.rs` (`mac-workspace-canvas.md`) |
| Settings mac: Appearance 22 theme + custom + random, Shortcuts dialog + rebind, What's new, Update, menu rebind (P10.5 + P10.13) | `mac/Sources/FeatureSettings/{Theme,Shortcuts,Update}/`, `AppShell/Menu/`, `ffi-swift/src/{appearance,shortcuts,update}_ffi.rs` (`mac-settings-theme.md`) |
