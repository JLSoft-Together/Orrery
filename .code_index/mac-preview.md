# mac-preview: xem trước Android (layout / drawable), ảnh, Flutter trong pane Files

Đường vào: `apps/mac/Sources/FeatureFiles/Views/FilesView.swift::previewed` (chip "Xem trước").

| File | Vai trò |
|---|---|
| `FeatureFiles/Model/RenderRules.swift` | nhận file (`res/{layout,drawable,mipmap,color}*/*.xml`, đuôi ảnh), nằm trong project (realpath), thiết bị / locale như Windows, args, parse, key lỗi |
| `FeatureFiles/Model/RenderPreviewModel.swift` | `ccm:layout-install-status` + `layout-status` -> render; `layout-download` chỉ khi bấm; `layout-uninstall` 1 confirm; event `ccm:layout-event` |
| `FeatureFiles/Model/PreviewImage.swift` | tải PNG loopback, giải mã ImageIO (max 16 MiB, 64 MP, thu max 2048) |
| `FeatureFiles/Views/{RenderPreviewPane,RenderResultViews}.swift` | trạng thái, tuỳ chọn, `ImageFileView` (ảnh / webp / 9-patch xem thô) |
| `FeatureFiles/Model/FlutterPreviewModel.swift`, `Views/FlutterPreviewPane.swift` | `ccm:fwp-scan/start/show/stop/get`, `ccm:run-devices`, event `ccm:fwp-state` |

## Bất biến

- Confirm tải do core hỏi (`host-core/src/hosts/run.rs::layout_confirm`), app không hỏi lại. Gỡ và chạy Flutter: core không hỏi, app hỏi 1 lần.
- Core không có kênh huỷ tải và không có kênh công khai dừng daemon render (tự tắt sau 10 phút rảnh).
- `available == false` và `jar == false` thì không cho tải.
- Model Flutter sống theo `FilesModel` (không theo view, để chuyển sửa / xem không dừng run); dừng khi tắt xem trước, đổi sang file không phải `.dart`, rời Files. Chỉ dừng run do chính nó bật.
- Scan Flutter theo file đang mở, start / lọc event theo `root` scan trả về.

## Chỗ hở

- App mac boot qua `core_prepare_env` -> `facade::config_from`, không gọi `resources::apply_layout_env`, nên bản đóng gói không có `CCM_LAYOUT_KIT` / `CCM_LAYOUT_JAR` / `CCM_LAYOUT_INIT`: status `jar:false`, UI báo "Chưa có bộ dựng".

Test: `apps/mac/Tests/FeatureFilesTests/{RenderPreviewTests,FlutterPreviewTests}.swift` (channel giả, thư mục tạm).
