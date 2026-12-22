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
- Cài APK: không tự gỡ app; lỗi chữ ký / hạ version thì mời Gỡ rồi cài lại (M12a).
- Chuỗi: `buildCheck.*`, `buildCompare.*`, `apkSize.*`, `releaseCheck.*` lấy từ catalog `ui-base` qua `HostL10n`; chuỗi riêng mac tiền tố `m5.`.

## Cài lại, file trong log, banner Files (M12a)

- `DeviceReinstall.swift`: nút chỉ hiện khi cài lỗi chữ ký / hạ version (APK); `ccm:dev-reinstall`, core hỏi confirm, app không hỏi. Mã lỗi cài sau khi gỡ báo "đã bị gỡ"; timeout / offline báo "không rõ".
- `RunLogRefs.swift`: `ProjectPath.inside` (chặn `..`, symlink ra ngoài) và `LogRef` cho run không phải flutter / android, dùng `term_find_links`; không gắn mức lỗi.
- `Router/FilesPane.swift`: `ProblemBar` trên pane Files; `AppModel+Problems.swift` chỉ mở file trong project.
- Test: `FeatureRunTests/RunM12Tests.swift`.

## Chưa có

- Lỗi build của config `custom` trong problem bar (Windows quét log bằng `term_core::problems`, mac chưa có FFI).
- Toolchain, scripts, libs, env check, i18n scan, ghim / xoá lịch sử Run, gửi / offer APK, verify chữ ký release.
