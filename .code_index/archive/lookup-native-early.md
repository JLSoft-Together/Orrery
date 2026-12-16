# lookup-native (dòng cũ dời từ lookup-native.md)

| Việc | Bắt đầu ở |
|---|---|
| Kênh typed, Registry, Legacy | `apps/core/crates/ui-api/src/lib.rs` (`ui-api.md`); type TS sinh `scripts/ts-gen.mjs` -> `packages/shared/src/gen/` |
| Giao thức PTY, OscScanner, ServerMsg | `apps/core/crates/term-proto/src/osc.rs`, `message.rs`, `control.rs` (`term-proto.md`) |
| Model terminal headless, LineCounted, snapshot | `apps/core/crates/term-core/src/model.rs`, `line_counted.rs`, `snapshot.rs`, `dump.rs` (`term-core.md`) |
| Typed token / variant / `ThemeId` / `ThemeStore` (WP-04.3) | `ui-base/src/theme/generated.rs` (sinh bởi `scripts/gen-theme-native.mjs`), win `ui/theme.rs`, mac `OrreryUI/Theme/ThemeStore.swift` |
| Theme runtime native, contrast | `apps/core/crates/ui-base/src/theme/resolve.rs::resolve` (`ui-base-theme.md`); token web -> JSON `tokens-export.md` |
