# MAC-C1: dọn lỗi nhỏ còn lại

Luật: `.planning/native-ui/mac-kit/rules.md`. Mẫu báo cáo giống `MAC-B3-report.md`, ghi vào `MAC-C1-report.md`. Model: sonnet.

1. Tab trong dialog: `OrreryUI/Kit/Select.swift::KitSelect` thành stop của `DialogRing` (Space / Enter / mũi tên xuống mở menu, mũi tên chọn, Enter chốt, Esc chỉ đóng menu, focus về lại ô). Quét mọi dialog dùng `DialogCard`: control SwiftUI thuần (Button, Toggle, Picker, TextField, onTapGesture làm nút) đang bị Tab bỏ qua thì chuyển sang kit hoặc gắn `dialogStop`. Báo cáo có bảng dialog -> số stop. Dialog chồng dialog và palette mở trên dialog: Tab chỉ chạy ở lớp trên cùng (test).
2. Tab Files do agent mở: mở lại app phải hiện lại đúng file. `Router/AppModel+AgentFiles.swift`, layout lưu ở `FeatureWorkspace/Model/WorkspaceLayout*`. Lưu path cùng tab, đọc layout cũ không có field vẫn chạy. File không còn: hiện lỗi rõ ở tab, không đóng tab. Không khôi phục bản nháp.
3. Đã chuyển vào Applications rồi mà huỷ thoát (`AppShell/AppController+Move.swift`, `Lifecycle/MoveToApplications.swift`): app nói rõ bản mới đã ở Applications và có nút mở lại từ đó; bấm lần sau không copy lần hai. Không tự xoá gì. Test bằng env giả, tuyệt đối không copy vào /Applications thật.

Nghiệm thu: mỗi mục có test đỏ trước, xanh sau. `full-test.sh` 0 lỗi, baseline cũ không đổi ngoài chỗ có lý do.
