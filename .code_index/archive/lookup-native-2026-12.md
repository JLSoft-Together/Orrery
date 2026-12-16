| Kit Windows nhóm 2 (List ảo hoá, Tree, Command, TabStrip, Splitter, ColorPicker, KeyCapture, Stepper, Accordion, QR, ImageCompare, Markdown, Chart) và hình học QR / markdown / chart | `apps/win/src/ui/kit/{list,tree,command,tabstrip,chart}.rs`, `core-vm/src/{qr,markdown,chart}` (`native-win-lists.md`, `core-vm-geom.md`) |

| Single instance (khoá data dir, ctl hello / quit / link / show, `instance.json`, tương thích Tauri 4.0 / 4.1) | `apps/core/crates/core-instance/src/lib.rs::acquire`, `flow.rs::second_instance`, `compat/mod.rs`; Windows `apps/win/src/boot/single.rs`, `boot/tauri_compat.rs` (`core-instance.md`) |
| Phản hồi theo thời gian O6 (phase 100 ms / 1 s / 3 s, hoãn 200 ms), lint | `apps/core/crates/core-vm/src/feedback.rs::{phase,shown,Pending}`, `scripts/lint-feedback.mjs` (`core-vm-feedback.md`) |
| Trait vỏ + fake, luật tầng crate | `apps/core/crates/host-core/src/lib.rs`, `apps/core/crates/layer-rules/tests/support/rules.rs` (`host-core.md`) |
| Kênh `ccm:*` chung, RoutedWorkspace, façade, FFI Swift, headless MCP | `apps/core/crates/host-core/src/ipc/mod.rs`, `workspace/routed.rs`, `facade.rs`, `apps/core/crates/ffi-swift/src/lib.rs`, `scripts/mac-core.mjs` (`host-core-native.md`) |
| Prefs `ccm.*` (prefs.json, merge, tombstone) | `apps/core/crates/core-prefs/src/store/mod.rs::Prefs`, vỏ `apps/shell/src/prefs.rs::dispatch` (`core-prefs.md`) |
| Font native (19 họ TTF, manifest, chọn UI / code font, nạp CoreText / GPUI) | `scripts/gen-fonts-native.mjs`, `assets/fonts/manifest.json`, `apps/core/crates/core-vm/src/fonts.rs`, `apps/win/src/ui/fonts.rs`, `apps/mac/Sources/OrreryUI/Fonts/FontRegistry.swift` (`fonts.md`) |

| Palette terminal (xterm 256, minimum_contrast) | `apps/core/crates/ui-base/src/term_palette/mod.rs::TermPalette` (`ui-base-term-palette.md`) |
| i18n native (t!, tn!, Catalog) | `apps/core/crates/ui-base/src/i18n/catalog.rs::Catalog`; export + golden `scripts/i18n-export.mjs`; chuỗi cứng `scripts/lint-ui-strings.mjs` |
| i18n chuỗi host (tray / menu, hậu tố mac / win) | `apps/core/crates/ui-base/src/i18n/host.rs::host_t` |
