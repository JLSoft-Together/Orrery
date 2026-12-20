# MAC-P5.13b report: phần treo của P5.13 (tab "+N", F2, launch mặc định theo project, resume, mở nhanh)

Tay con: subagent. Chi tiết file: `.code_index/mac-launch-tabs.md` (mục P5.13b). Không FFI mới, không commit.

## Bảng mục

| Mục | Trạng thái | Ghi chú |
|---|---|---|
| TAB-008 "+N" tab tràn | làm | `TabOverflow.plan` thuần; chip `+N` + menu tab ẩn; tab active luôn hiện; tone waiting / error khi tab ẩn cần bạn. `TabStrip` bỏ `ScrollView`, tab co giãn 88..220 như Chrome (đổi hành vi: trước ôm chữ) |
| TAB-005 F2 đổi tên | làm | `KeyDecision.renameTab` trong `KeyMonitor`; `AppModel.renameFocusedTab`. Cướp F2 cả khi terminal focus (đổi hành vi: htop / mc mất F2) |
| LCH-005 mặc định theo project | làm | agent, model, template id (quyền nằm trong template) theo đường dẫn project; key `ccm.mac.launch.projectDefaults.v1`, MRU max 60; ghi sau launch thật trên máy local, không ghi khi resume; áp mặc định không ghi đè pref agent / model toàn cục |
| LCH-007 Tiếp tục session | làm | nguồn có sẵn: feed Lịch sử (`history.data.all`, có `cwd` + `sessionId`); 8 hàng + "xem thêm" (max 40); shimmer khi feed chưa tải; ẩn khi rỗng; mở pane chạy lệnh resume, không gửi prompt; đã mở thì focus pane cũ |
| LCH-008 hàng mở nhanh | làm một phần | Mở file, Thay đổi + Git log (chỉ khi là repo), Duyệt thư mục, Home. Dev URL + Trình duyệt hiện disabled "Chưa có" (mac chưa có đích) |
| LCH-006 "Dùng gần nhất" | làm một phần | tag trên hàng Recent đầu tiên. Yêu thích: treo, chưa có nguồn favorites trên mac |
| PHD head_actions | treo | cần FFI mới |
| RestorePicker (LAY-009/010) | treo | cần core `restore` qua FFI |
| LCH-010 account chip | treo | chưa có nguồn accounts trong Swift |
| TAB-011 / 012 | treo | spring load, flash tab |

## Quyết định cần chủ nhân

- F2 cướp cả khi terminal đang focus (shell chạy htop / mc sẽ mất F2, agent claude / codex không dùng F2). Muốn giữ F2 cho terminal thì chỉ cần thêm điều kiện `!ctx.terminalFocused` ở `KeyRouter.decide`, nhưng khi đó F2 gần như không dùng được trên pane terminal.
- Provider của session đã kết thúc trong feed Lịch sử không có: danh sách resume mặc định `claude --resume` (giống nút resume trang Lịch sử); session codex đã kết thúc có thể ra lệnh sai agent.
- Bàn phím form launch: các hàng resume / mở nhanh là nút tab-focusable, chưa có mũi tên roving riêng.
- Tab strip không còn cuộn ngang: tab dưới 88 px không còn, tràn thì vào chip "+N".

## Chờ chủ nhân duyệt (ảnh)

Không thêm snapshot nào (form launch, chip "+N" chưa có scene). Cần nhìn bằng mắt: chip "+N" ở strip hẹp, nhóm "Tiếp tục session" + "Mở nhanh" trong sheet New Session. Chưa chụp ảnh nào, không có ảnh tạm.

## Test

Thêm: `TabOverflowTests` (6), `LaunchP513bTests` (9), `P513bShellTests` (4). Kết quả build / test ghi ở dưới.

Kết quả: `swift build --build-tests -j 4` xanh; 3 suite mới 19 test xanh (`TabOverflowTests`, `LaunchP513bTests`, `P513bShellTests`). Full suite 259 suite, chỉ fail snapshot ngoài phạm vi gói: `MonitorSceneTests.testInbox` (6 ảnh, gói P4.14 FeatureInbox) và `OrreryUISnapshotTests` galaxy (`KitGeom` charts / markdown / qr, `KitSnapshot` button states; gói P10.5 theme). Không re-record baseline nào. `mac-arch-check` 25 (không vượt). `npm run qa -- --no-native --no-cargo` 6/6 pass. Đã xoá thư mục build và file tạm trong scratchpad.
