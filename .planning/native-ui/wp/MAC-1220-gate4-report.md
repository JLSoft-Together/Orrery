# MAC-1220 gate 4: full mac suite on HEAD 98b27478

Ngày: 2026-12-20. Máy: macOS, `-j 4`, serial (`--no-parallel`), `ORRERY_FONTS_DIR=assets/fonts`.

## Kết quả

- `swift build --build-tests -j 4`: Build complete (27.6s), chỉ warning ld `__eh_frame section too large` ở AppShellTests (có sẵn, không đổi hành vi).
- `swift test --skip-build --no-parallel`: 20 test bundle, 1276 test case passed, 0 failed, 0 skipped.
- Không có đỏ: không hồi quy, không snapshot đổi, không chập chờn. Không ghi baseline mới, không có ảnh chờ duyệt.
- `FeatureNotifyTests/NotifyTests` (dòng 73, `defaultFontSize` -> `Prefs.terminalFontSizeDefault` 14) và test Settings liên quan: xanh. `WorkspaceOrcaMetricsTests.testTerminalFontDefaultAppliesOnlyWhenUnset` xanh.
- `node scripts/index-check.mjs`: ok 143 file, 0 lỗi.
- `node scripts/mac-arch-check.mjs`: 25 violations (đích <= 25, đạt đúng max).
- `npm run qa -- --no-native`: 0/0 pass (26 file đổi, không có check TS/cargo liên quan nên bỏ qua hết).

## Việc còn lại

Không. Không sửa code, không commit.
