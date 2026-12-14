Chủ nhân, con đã đọc các tài liệu chỉ định, `.planning/PROGRESS.md` và các Vue components liên quan. Con đã loại các ý trùng với 12 đề xuất v109 và 7 mục 23/11 đã được chọn. Đề xuất dưới đây là nghiên cứu, không sửa file.

## Đề xuất

### C1. Chế độ gọn cho session rail

**Nhóm:** UI/UX · **Công sức:** S

**Vấn đề:** Mỗi session chiếm tối thiểu 48 px, còn Settings chưa có tùy chọn mật độ của rail. Khi có nhiều session, phải cuộn nhiều hơn. [RailRowItem.vue:71](F:/work/web/Orrery/apps/web/src/features/next/components/rail/RailRowItem.vue:71), [SettingsWorkspace.vue:40](F:/work/web/Orrery/apps/web/src/features/settings/components/SettingsWorkspace.vue:40)

**Đề xuất:** Thêm lựa chọn `Thoáng / Gọn` trong Settings. Chế độ gọn giảm chiều cao row và chỉ hiện thông tin phụ khi focus hoặc hover. Không đổi nội dung hoặc màu trạng thái.

**Trước**
```text
Project A
  [session, status, metadata]
  [session, status, metadata]
```

**Sau**
```text
Project A
  [session, status]
  [session, status]
  metadata khi focus
```

**Rủi ro:** Row thấp hơn có thể khó bấm; cần giữ target tương tác đủ lớn và mặc định giữ chế độ hiện tại.

**File chạm:** `rail/RailRowItem.vue`, `settings/components/SettingsWorkspace.vue`, `next` i18n.

---

### C2. Gộp điều khiển đầu rail thành một hàng

**Nhóm:** UI/UX · **Công sức:** S

**Vấn đề:** Rail dành một hàng cho search và mở project, rồi thêm một hàng riêng cho lựa chọn nhóm theo project hoặc status. Đây là phần chiều cao cố định trước danh sách session. [LiveRail.vue:650](F:/work/web/Orrery/apps/web/src/features/next/components/rail/LiveRail.vue:650), [LiveRail.vue:667](F:/work/web/Orrery/apps/web/src/features/next/components/rail/LiveRail.vue:667)

**Đề xuất:** Giữ search làm phần tử chính; chuyển lựa chọn nhóm vào nút nhỏ cạnh search. Nút `+` vẫn hiện riêng. Chọn nhóm mở menu ngắn, nhớ lựa chọn lần trước.

**Trước**
```text
[Search                         +]
[Nhóm: Project | Status          ]
[Danh sách session]
```

**Sau**
```text
[Search              Nhóm ▾  +]
[Danh sách session]
```

**Rủi ro:** Chế độ nhóm ít được nhận ra hơn; nút phải có label trợ năng và tooltip.

**File chạm:** `next/components/rail/LiveRail.vue`, `NextShell.vue`, `next` i18n.

---

### C3. Gom tín hiệu trạng thái trên tab

**Nhóm:** UI/UX · **Công sức:** M

**Vấn đề:** Tab có thể cùng lúc mang trạng thái agent, Telegram, file chưa lưu, zoom và attention. Một phần là icon trực tiếp, một phần chỉ đọc được qua screen reader. Khi có nhiều tab, phân biệt tín hiệu quan trọng khó hơn. [WorkspaceView.vue:1917](F:/work/web/Orrery/apps/web/src/features/workspace/components/WorkspaceView.vue:1917), [WorkspaceView.vue:1942](F:/work/web/Orrery/apps/web/src/features/workspace/components/WorkspaceView.vue:1942), [WorkspaceView.vue:1956](F:/work/web/Orrery/apps/web/src/features/workspace/components/WorkspaceView.vue:1956), [WorkspaceView.vue:1971](F:/work/web/Orrery/apps/web/src/features/workspace/components/WorkspaceView.vue:1971)

**Đề xuất:** Đặt một tín hiệu ưu tiên trên tab theo thứ tự cần xử lý, lỗi, đang chạy. Giữ các trạng thái phụ trong tooltip hoặc menu tab; không bỏ thông tin và không đổi màu theme.

**Trước**
```text
[agent ● Telegram • dirty • zoom]
[agent ● waiting • dirty]
```

**Sau**
```text
[agent !]  tooltip: lỗi, Telegram, dirty, zoom
[agent ?]  tooltip: cần trả lời, dirty
```

**Rủi ro:** Người dùng có thể bỏ lỡ tín hiệu phụ; tooltip và menu phải liệt kê đầy đủ, ưu tiên lỗi và chờ user.

**File chạm:** `workspace/components/WorkspaceView.vue`, `workspace/lib/tabStrip.ts`, `workspace` i18n.

---

### C4. Chuyển Quick Setup thành onboarding theo từng đợt

**Nhóm:** UI/UX · **Công sức:** M

**Vấn đề:** Lần đầu mở app, Quick Setup hiện thành modal phủ màn hình với tối đa 6 mục cấu hình. Hướng dẫn tour đợi modal đóng mới bắt đầu. [QuickSetup.vue:212](F:/work/web/Orrery/apps/web/src/features/settings/components/QuickSetup.vue:212), [QuickSetup.vue:233](F:/work/web/Orrery/apps/web/src/features/settings/components/QuickSetup.vue:233), [OnboardingTour.vue:199](F:/work/web/Orrery/apps/web/src/features/settings/components/OnboardingTour.vue:199)

**Đề xuất:** Chỉ hỏi bước tối thiểu để bắt đầu, như chọn project. Các mục notification, hooks và status line chuyển thành checklist không chặn trong Settings, có thể mở lại sau.

**Trước**
```text
[Modal Quick Setup]
[6 mục cấu hình]
[Later] [Done]
→ sau đó mới vào tour
```

**Sau**
```text
Workspace dùng được ngay
[Chọn project]
Checklist cấu hình còn lại trong Settings
```

**Rủi ro:** Người mới có thể không bật notification hoặc hooks; checklist cần hiện trạng rõ và có đường quay lại.

**File chạm:** `settings/components/QuickSetup.vue`, `OnboardingTour.vue`, `SettingsMenu.vue`, i18n.

---

### C5. Tìm session khi rail thu gọn

**Nhóm:** UI/UX · **Công sức:** S

**Vấn đề:** Khi rail ở icon mode, `LiveRail` ẩn cả search slot và lựa chọn nhóm; danh sách còn monogram project cùng các dấu trạng thái. [NextShell.vue:314](F:/work/web/Orrery/apps/web/src/features/next/components/NextShell.vue:314), [LiveRail.vue:650](F:/work/web/Orrery/apps/web/src/features/next/components/rail/LiveRail.vue:650), [LiveRail.vue:667](F:/work/web/Orrery/apps/web/src/features/next/components/rail/LiveRail.vue:667), [RailCollapsed.vue:66](F:/work/web/Orrery/apps/web/src/features/next/components/rail/RailCollapsed.vue:66)

**Đề xuất:** Thêm thao tác tìm session ngay trong rail thu gọn. Khi mở, hiện popover nhỏ để lọc theo tên session hoặc project; không mở rộng rail và không thêm trường thường trực.

**Trước**
```text
[ A ]
[ B ]
[ C ]
```

**Sau**
```text
[ 🔎 ]  mở khi cần
[ A ]
[ B ]
[ C ]
```

**Rủi ro:** Dễ nhầm với tìm lệnh toàn app; label cần ghi rõ là tìm session.

**File chạm:** `NextShell.vue`, `LiveRail.vue`, `RailCollapsed.vue`, `next` i18n.

---

### C6. Lưu lịch sử log của Run theo từng lần chạy

**Nhóm:** nâng cấp · **Công sức:** M

**Vấn đề:** Run store chỉ giữ tối đa 5.000 dòng mỗi session; sau khi renderer reload, log cũ của các session được nhận lại không có sẵn. [run.ts:34](F:/work/web/Orrery/apps/web/src/features/run/stores/run.ts:34), [run.ts:96](F:/work/web/Orrery/apps/web/src/features/run/stores/run.ts:96), [run.ts:126](F:/work/web/Orrery/apps/web/src/features/run/stores/run.ts:126)

**Đề xuất:** Lưu log cục bộ theo lần chạy, kèm project, thời gian, cấu hình và exit code. Có danh sách để mở lại, xóa từng bản ghi và giới hạn dung lượng. Không gửi log ra ngoài.

**Trước**
```text
Run mới
[log RAM, tối đa 5.000 dòng]
Renderer reload → log cũ mất
```

**Sau**
```text
Lịch sử Run
[09:20  build  exit 0]
[09:14  app    exit 1]
Mở log hoặc xóa bản ghi
```

**Rủi ro:** Log có thể chứa path hoặc dữ liệu nhạy cảm; lưu local, áp dụng secret masking và giới hạn dung lượng.

**File chạm:** `run/stores/run.ts`, `run/components/RunLog.vue`, `core-desk/src/run/`, `core-disk` hoặc storage cục bộ của app.

---

### C7. Lưu agent mặc định theo project

**Nhóm:** mới · **Công sức:** S

**Vấn đề:** LaunchPicker đặt `workspace.preset` làm lựa chọn hiện tại, còn danh sách recent project chỉ ghi lại agent và thời điểm hoạt động. Chưa thấy tùy chọn mặc định agent riêng cho từng project. [LaunchPicker.vue:49](F:/work/web/Orrery/apps/web/src/features/workspace/components/LaunchPicker.vue:49), [LaunchPicker.vue:110](F:/work/web/Orrery/apps/web/src/features/workspace/components/LaunchPicker.vue:110), [LaunchPicker.vue:236](F:/work/web/Orrery/apps/web/src/features/workspace/components/LaunchPicker.vue:236)

**Đề xuất:** Cho phép đặt agent mặc định theo project ngay trong LaunchPicker. Lựa chọn chỉ áp dụng khi mở session mới trong project đó; user vẫn có thể đổi trước khi mở.

**Trước**
```text
Chọn agent mỗi lần mở project
[Claude] [Codex] [Shell]
```

**Sau**
```text
Project A, mặc định Codex
Project B, mặc định Claude
Có thể đổi trước khi mở
```

**Rủi ro:** Default có thể lỗi thời khi CLI chưa cài hoặc không khả dụng; khi đó báo rõ và yêu cầu chọn agent khác.

**File chạm:** `workspace/components/LaunchPicker.vue`, `workspace/stores/workspace.ts`, `core/stores/settings.ts` hoặc project settings local, i18n.

---

### C8. Bookmark vị trí quan trọng trong terminal

**Nhóm:** mới · **Công sức:** M

**Vấn đề:** TermPane có tìm trong scrollback của một pane, nhưng chưa thấy chức năng lưu mốc để quay lại một đoạn output đáng chú ý. [TermPane.vue:10](F:/work/web/Orrery/apps/web/src/features/workspace/components/TermPane.vue:10)

**Đề xuất:** Cho phép thêm bookmark tại dòng đang xem, đặt tên ngắn như `build error` hoặc `server ready`, và nhảy giữa các mốc. Giữ mốc trong phiên terminal đó; không phân tích hoặc gửi nội dung ra ngoài.

**Trước**
```text
Terminal output dài
Cuộn tìm lại lỗi bằng tay
```

**Sau**
```text
[build error] [server ready]
Chọn mốc để nhảy tới dòng
```

**Rủi ro:** Mốc có thể lệch khi buffer bị xóa hoặc terminal reset; xóa bookmark khi marker không còn hợp lệ.

**File chạm:** `workspace/components/TermPane.vue`, `workspace/lib/ptyClient.ts` hoặc logic xterm riêng, `workspace` i18n.

---

### C9. Bộ lọc nhanh session trong rail

**Nhóm:** nâng cấp · **Công sức:** S

**Vấn đề:** Rail next hiện cho nhóm theo project hoặc status, nhưng không có ô nhập để lọc tên session trực tiếp. Nút search trong NextShell mở Command Palette thay vì lọc danh sách rail. [LiveRail.vue:629](F:/work/web/Orrery/apps/web/src/features/next/components/rail/LiveRail.vue:629), [NextShell.vue:315](F:/work/web/Orrery/apps/web/src/features/next/components/NextShell.vue:315)

**Đề xuất:** Thêm lọc theo tên session hoặc project trong rail mở rộng, dùng `Ctrl+F` khi rail đang focus. Giữ nguyên group mode và hiển thị thông báo khi không có kết quả.

**Trước**
```text
Nhóm: Project | Status
[Danh sách đầy đủ]
```

**Sau**
```text
[lọc session hoặc project]
[Chỉ các kết quả khớp]
```

**Rủi ro:** Thêm trạng thái lọc có thể khiến session bị ẩn ngoài ý muốn; cần nút xóa lọc dễ thấy và không thay đổi group mode.

**File chạm:** `next/components/rail/LiveRail.vue`, `next/components/NextShell.vue`, `next/lib/railLive.ts`, i18n.

---

### C10. Lưu mốc tham chiếu cho Run log

**Nhóm:** nâng cấp · **Công sức:** M

**Vấn đề:** Log của Run bị cắt ở 5.000 dòng, và sau reload không có lịch sử log cũ. Điều này làm khó đối chiếu một lỗi đã xuất hiện trước khi sửa. [run.ts:34](F:/work/web/Orrery/apps/web/src/features/run/stores/run.ts:34), [run.ts:96](F:/work/web/Orrery/apps/web/src/features/run/stores/run.ts:96)

**Đề xuất:** Sau khi có lịch sử Run ở C6, cho phép đánh dấu một lần chạy làm mốc và so sánh với lần chạy mới: exit code, thời lượng và các dòng log khác nhau. Xử lý hoàn toàn local.

**Trước**
```text
Run trước: log không còn
Run hiện tại: lỗi
```

**Sau**
```text
So sánh lần chạy
[exit 1 → 0] [thời lượng]
[log khác nhau]
```

**Rủi ro:** So sánh log có thể nhiễu bởi timestamp và path; chuẩn hóa các trường biến động, cho phép mở nguyên văn để kiểm tra.

**File chạm:** `run/stores/run.ts`, `run/components/RunLog.vue`, thành phần lịch sử Run mới, `core-desk/src/run/`.

## Thứ tự ưu tiên

1. C2 gộp điều khiển rail.
2. C1 chế độ gọn cho session rail.
3. C5 tìm session trong rail thu gọn.
4. C3 gom tín hiệu trạng thái trên tab.
5. C4 onboarding theo từng đợt.
6. C6 lịch sử log Run.
7. C7 agent mặc định theo project.
8. C9 bộ lọc nhanh session.
9. C8 bookmark terminal.
10. C10 so sánh Run log, phụ thuộc C6.