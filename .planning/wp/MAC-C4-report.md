# MAC-C4: báo cáo

Trạng thái: 5 mục xong phần code và test. Chưa thấy thông báo thật trên máy.

## Nguyên nhân

- `agent_alert::allowed` chỉ cho 4 loại qua, các loại còn lại bị bỏ.
- `disk`: core emit `desk:disk-alert` nhưng không chỗ nào chuyển cho collector, nên Toaster chưa từng nhận được cảnh báo ổ đĩa.
- Nút gửi thử gọi kênh `ccm:notify-test`, core không có kênh này. App đang ở trước thì macOS cũng không hiện banner.

## Đã đổi

Mục 1, 3 (core):
- `core-toast`: `to_native_message` thêm `terminalId` cho sensitive, job, note và `event` cho note. Đợt có từ trước lúc mở app thì im: job theo `stateSince`, sensitive theo giờ của event, idle theo lúc quá ngưỡng. Job tạo mới sau khi mở app mà lần đầu thấy đã bị chặn thì có báo, mỗi đợt 1 lần.
- `core-desk/src/disk/mod.rs::mark_first` đánh dấu lần đo đầu của mỗi ổ; `host-core/src/desk_wire.rs::goes_to_serve` + `core.rs::emit` chuyển cảnh báo sau đó cho collector, chỉ khi backend là native.
- `agent_alert.rs`: mỗi loại có khoá và mức project riêng. `job`, `sensitive`, `idle`, `disk` chỉ theo công tắc cột toast + master, không đọc khoá `ccm.notify.*` không tồn tại. `note` theo công tắc `waiting` hoặc `done` (cả hai cột). `app_flags::KEYS` và `coreFlagIDs` thêm `ccm.notify.waiting`, `ccm.notify.done` (15 khoá).
- Bấm: job, sensitive, note có session thì mở đúng session; disk mở trang Disk (`&page=disk` -> `AlertLink.disk`); idle, limit, job không có session thì mở app.

Mục 2, chống trùng:

| Cặp | Giữ | Công tắc điều khiển |
|---|---|---|
| sensitive / security (session đang chờ quyền) | security của Swift | `ccm.notify.waiting` |
| job / waiting (session của job đang chờ) | waiting của Swift | `ccm.notify.waiting` |
| idle / done | cả hai, vì khác sự việc: `done` là lượt vừa xong, `idle` là session, server bị bỏ quên quá số phút đã đặt | mỗi loại một công tắc |
| note / waiting, done | cả hai, vì note là lời agent tự gửi | waiting, done |

- sensitive hoặc job đã hiện trước đó không quá 10 giây thì bị gỡ khi thông báo của Swift tới lượt. `ccm.notify.waiting` tắt thì sensitive, job hiện bình thường.

Mục 4: nút đã có sẵn. Nay gửi `notify.test` (`SettingsModel.sendNotifyTest`), mất kết nối core thì báo lỗi, thông báo tắt thì nút mờ. Riêng thông báo thử được hiện khi app ở trước (`willPresent`). Chữ "Windows" trong nội dung thử được bỏ trên mac.

Mục 5: không loại nào phải ẩn công tắc.

## Số kiểm

- Đỏ trước: Rust `native.rs` 6 test mới đỏ, `agent_alert` 1 đỏ; Swift 13 assertion đỏ trong 6 test, chạy với API khung chưa có hành vi. Test chống trùng, `goes_to_serve`, `mark_first` và test `core-bin` viết cùng lúc với code, không có lượt đỏ.
- Rust `-p host-core -p core-desk -p core-toast -p core-bin -p layer-rules`: 2517 pass, 0 fail. Có 1 test chạy `orrery-core serve` thật với backend native: disk, note, test ra đúng loại.
- Swift `full-test.sh`: 2537 test, 0 fail, 20/20 bundle. Một lượt trước đó build hỏng (thiếu dấu cách), đã sửa và chạy lại từ build.
- Clippy `-D warnings` host-core, core-desk, core-toast, core-serve, core-bin: 0 lỗi. `native-arch-check`, `lint-test-ids`: 0 lỗi.
- Còn đỏ ở file gói này không sửa: `lint-ui-strings` 3, `lint-feedback` 1 (`apps/win/.../pane_sync.rs`), `mac-arch-check` 6, `index-check` 1 (`CLAUDE.md`).

## CHƯA KIỂM

- Chưa chạy app thật: chưa thấy thông báo hiện, chưa bấm, chưa thử nút gửi thử, chưa đo ổ đĩa sắp đầy thật.
- `willPresent` và việc gỡ thông báo đã hiện chỉ kiểm ở phần quyết định, chưa kiểm với macOS.
- Chưa chạy cả workspace Rust, chưa build `apps/win`.

## Cần biết

- `job` là "job nền bị chặn, cần trả lời", không phải "job xong" như brief ghi. Core không có thông báo job xong, con không thêm.
- Ổ đĩa mức danger trên mac giờ cũng đi tới điện thoại đã ghép và báo cáo Telegram (nếu đã bật), theo thiết kế có sẵn mà trước đây không chạy.
- Ổ đã đầy từ trước lúc mở app thì im, chỉ báo khi xuống mức nặng hơn hoặc đầy lại sau khi đã thoát.
- sensitive tới sau khi chủ nhân đã trả lời xong câu hỏi quyền thì vẫn có thể báo thêm.
- Cột toast của `waiting` và `done` trên mac không chặn thông báo do Swift báo (Swift chỉ đọc cột app), nay chỉ có tác dụng với `note` và điện thoại. Con không đổi, vì `done` cột toast mặc định tắt: nối vào thì mất thông báo done của mọi người.
- Đợt bị chặn bởi quiet hours, công tắc hoặc app ở trước thì coi như đã qua.

## Báo Windows

- Hành vi giữ nguyên: mọi nhánh mới nằm sau cờ `native`. `desk:disk-alert` có thêm trường `first`.
- Theo code, trên Windows `disk` cũng không tới Toaster (không ai chuyển `desk:disk-alert`), và nút gửi thử gọi `ccm:notify-test` là kênh core không có. Con chưa chạy Windows để xác nhận.

## Commit message đề xuất

```
feat(mac): job, disk, sensitive, idle and agent notes show as notifications

- each kind follows its own switch, quiet hours, snooze and project level,
  once per episode, silent when it began before the app opened
- a permission or waiting notice replaces the sensitive or job one
- disk alerts reach the collector on a native host and open the Disk page
- the test button sends a real notification, also with the app in front
```
