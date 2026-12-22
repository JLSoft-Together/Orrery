# mac-run: Run pane M5 (config, build, release, cài APK)

Module `apps/mac/Sources/FeatureRun`. Log / device / Devices cũ: `mac-tools.md`.

| Việc | File |
|---|---|
| Sheet đang mở (`RunSheet`), mở / đóng, bỏ khi đổi `cwd` | `RunModel+Sheets.swift`, `RunToolbar.swift::RunSheetHost` |
| Sửa / thêm / xoá config, nhập từ project | `RunConfigDraft.swift` (`SecretMask`), `RunConfigEditor.swift`, `RunConfigDialog.swift` |
| Problem bar, mở file:dòng | `RunProblems.swift`, `ProblemBar.swift`, `Router/AppModel+Problems.swift`, `FeatureFiles/Model/FilesModel+Reveal.swift` |
| Kiểm bản build, lịch sử, so build, so APK | `BuildModel.swift`, `BuildFormat.swift`, `BuildDialog.swift` |
| Release check, build release, giả lập | `ReleaseModel.swift`, `ReleaseDialog.swift` |
| Cài APK (Devices) | `DeviceInstall.swift`, `DeviceInstallView.swift` |
| Test | `FeatureRunTests/RunM5Tests.swift`, `SceneSnapshotTests/RunM5SceneTests.swift` |

## Invariant

- Lưu config: đọc lại `ccm:run-configs` trước, khác bản đã nạp (hoặc đã xoá) thì không ghi, báo conflict.
- Giá trị env: mask mặc định; `RunConfigDraft` che cả `description` / mirror. Lệnh / args trong màn nhập đi qua `SecretMask.command`.
- Build release chỉ sau confirm và `green`; `ReleaseBuildModel` nhớ session event đến trước reply của start.
- Cài APK: app không gỡ app, không xoá dữ liệu; lỗi chữ ký / hạ version chỉ giải thích.
- Chuỗi: `buildCheck.*`, `buildCompare.*`, `apkSize.*`, `releaseCheck.*` lấy từ catalog `ui-base` qua `HostL10n`; chuỗi riêng mac tiền tố `m5.`.

## Chưa có

- Gỡ rồi cài lại (core thiếu channel gỡ app trên thiết bị).
- Lỗi build của config `custom` (Windows quét log bằng `term_core::problems`, mac chưa có FFI).
- Toolchain, scripts, libs, env check, i18n scan, ghim / xoá lịch sử Run, gửi / offer APK, verify chữ ký release.
