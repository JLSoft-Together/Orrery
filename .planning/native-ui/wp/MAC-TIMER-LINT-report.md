# MAC-TIMER-LINT report

Lint `own-timer`: 11 vi phạm, cả 11 hợp lệ (đã vào `scripts/lint-feedback.allow`). 1 sửa nhỏ ở Swift. Rust không có chỗ nào có vấn đề thật.

| file:line | loại | quyết định | lý do |
|---|---|---|---|
| apps/win/src/features/changes/text_sel.rs:233 | auto-scroll tick kéo chọn | allow | loop tự break khi hết drag hoặc entity bị drop |
| apps/win/src/features/files/select.rs:232 | auto-scroll tick kéo chọn | allow | như trên |
| apps/win/src/features/rail/beat.rs:50 | nhịp animation 83ms | allow | chỉ chạy khi đang thấy, break khi không còn spin |
| apps/win/src/features/rail/beat.rs:77 | ngủ khi mất focus | allow | one-shot, huỷ khi focus lại |
| apps/win/src/features/workspace/hover.rs:43 | delay hover seam | allow | one-shot, huỷ khi rời |
| apps/mac/Sources/FeatureDisk/HistoryRecap.swift:112 | flash copied 1.5s | sửa + allow | trước: Task không huỷ, bấm 2 lần thì lần 1 tắt flash sớm, giữ self mạnh. Nay lưu `copiedTask`, huỷ khi bấm lại, `[weak self]` |
| apps/mac/Sources/FeatureGit/Log/GitLogModel+Detail.swift:220 | flash nhãn copy 1.5s | allow | chỉ xoá khi nhãn còn khớp, `[weak self]` |
| apps/mac/Sources/FeatureGit/Log/GitLogModel.swift:133 | debounce | allow | huỷ khi lệnh mới / cancelDebounce |
| apps/mac/Sources/FeatureOrbit/Model/OrbitModel.swift:108 | notice 1 lần | allow | `noticeTask` huỷ khi notice mới |
| apps/mac/Sources/FeatureRail/Model/RailModel+Shell.swift:20 | debounce gõ filter | allow | `filterTask` huỷ khi gõ tiếp / clear |
| apps/mac/Sources/FeatureWorkspace/Model/WorkspaceModel+Canvas.swift:95 | undo window | allow | `undoTask` huỷ, token chống expire nhầm |

Build `swift build --build-tests` pass; test filter không khớp test nào (0 chạy), chỉ build xác nhận; scratch đã xoá.
