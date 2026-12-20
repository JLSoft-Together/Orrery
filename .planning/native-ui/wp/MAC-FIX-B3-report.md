# MAC-FIX-B3 report

Nguồn: MAC-1220-batch3-review.md. Arch: 41 -> 25 vi phạm (đích 28).

MED
1. `openSettings` thoát compact; tray / show deminiaturize (AppController).
2. Hàng Changes luôn hiện Tag staged / partial, `accessibilityAction(named:)` stage / unstage.
3. `L.bundle(for:)` cache en / vi; `HaystackCache` folded theo entry; `SettingsModel.hits` memo theo (query, language, env).
4. Esc trong ô nhập không thoát Settings; chỉ xoá query khi đang tìm (`KeyContext.textInputFocused`, `settingsQueryActive`).
5. Note không startLine = mức file (`DiffNotesPrompt.fileLevel` 0, `markFileLevel` đổi `path:0` thành `path (cả file)`), không sửa core / ffi.

LOW làm: 6 numstat song song; 7 `accessibilityActions` cho slot hover; 8 pill mode nhãn a11y + tooltip "Chuyển sang ..."; 9 keepSide ra `.task(id:)`; 10 Cmd+L bỏ qua khi compact / focus; 13 ScopeChip co chữ + focus ring; 14 3 hàng Cmd+K / J / I về trang Phím tắt; 15 SetLockNote không nút ngõ cụt, bỏ tải `remote-status` / `dev-snapshot` khi gate đóng.
LOW giữ: 11, 12.

Token mới: `OrreryUI/Theme/KitFont.swift` (`kitFont`, `RGBA.clear`, `Dim.GitLane.rgba`).
Test: `AppShellTests/SettingsFixB3Tests`, `FeatureGitTests/FixB3Tests`; sửa `OrcaShellWireTests.testSideModelCacheKeepsSixProjects` (keepSide gọi tường minh).
Full suite serial: lỗi còn lại chỉ snapshot rail / app-rail / KitSnapshot testButtonStates, thuộc vùng MAC-ORCA-C2 (Rail rows, Icon, StatusBadge). Không có baseline nào của gói này đổi.
