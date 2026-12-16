# WIN-GAPS-1216

1. `kit::row` (apps/win/src/ui/kit/list_row.rs) gắn `kit.row.<name>`; dùng ở features/settings/pages.rs (nav) và features/settings/search.rs (hit). Lint coi `row` cùng kind với mac.
2. Tìm Settings: vm/settings_reg.rs dùng `core_vm::settings::entries(false)` (106 mục) + `search_settings`; registry.rs, search.rs, view.rs đổi sang `SettingsHit`. Test: registry.rs, settings_reg.rs, tests/settings_frame.rs.
3. Palette: palette_rank.rs bucket qua core_vm, `Size::PALETTE_ROW` 52, nút `kit.button.palette-clear`, i18n `palette.clear` en/vi. Test tests/palette_win.rs.
4. Segment: palette scope tab đổi `kit.segment.*` thành `kit.segmented.*`; kit segmented widget vốn đã dùng `segmented`. Scenario / script không dùng `kit.segment.`.

Kết quả: cargo test xanh (679 lib + integration), clippy -D warnings xanh. lint-test-ids 0 error, warnings 80 -> 79, parity 32/54 (59%) -> 32/53 (60%). e2e-coverage 0 error. lint-feedback 0 violation.
