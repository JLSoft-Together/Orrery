# R-mobile: Orrery Remote (app điện thoại), audit UX + đề xuất mới

Ngày 2026-12-14. Chỉ đọc code, không build. Đường dẫn `lib/...` là `apps/mobile/lib/...`.

Đã có sẵn trên điện thoại (KHÔNG đề xuất lại): widget màn hình chính (`android/.../OrreryWidgetProvider.kt`), Quick Settings tile (`OrreryTileService.kt`), thông báo ongoing "running" (`push/local_notifier.dart:79`), nút trả lời menu ngay trên thông báo (`noticeActions`, `local_notifier.dart:34`), tạm dừng push 1 giờ (`push/push_pause.dart:9`), hàng đợi Chờ bạn + Hoãn 15/60 phút (`remote/queue_cap.dart:3`, `ui/queue/`), "Từ lúc bạn đi vắng" (`ui/away/`), đọc giọng nói + gửi ảnh trong chat (`media/dictation.dart`, `media/image_upload.dart`), cài APK từ thông báo (`install/`), run log + gửi crash vào agent (`ui/run/`), checklist, clip, git stage / commit / discard (`ui/viewers/changes_page.dart`), khoá app + danger guard (`security/`). Đề xuất cũ nf-data.js / nf-data-g.js (P1-P6, E1-E6, G1-G5) cũng không lặp.

## Phần 1. Audit UX (7 điểm đau)

## A1 Lỗi "Máy đang offline." không nói máy nào, vì sao, làm gì
- Loại: UX
- Vấn đề: mọi lệnh thất bại đi qua `errorText` (`ui/commands.dart:9-23`) và chỉ map code `'offline'` thành 1 chuỗi `errOffline` = "Máy đang offline." (`l10n/app_vi.arb:53`); `BundleMachineApi.command` trả `offline` khi `session == null` (`ui/machine_api.dart:62-63`) và cả khi desktop từ chối lệnh qua `closeCodeAfterOffline` (`remote/connection.dart:343-349`). Home vẫn hiện chip LAN xanh (`app/machine_card.dart:122`, ảnh `shots/01-machines.png`), nên người dùng ghép 2 máy thấy mâu thuẫn. Có sẵn `reasonLabel` (`ui/widgets/link_widgets.dart:21-34`, 8 lý do) nhưng toast không dùng.
- Đề xuất: bỏ toast chung, thay bằng thông điệp 3 tầng có tên máy: (1) điện thoại mất mạng, (2) relay không thấy máy "Dev PC" (desktopAbsent / remoteOff / restarting), (3) máy có mặt nhưng từ chối lệnh (rate, denied, proto). Kèm 2 nút "Thử lại" và "Xem trạng thái máy". Truyền `LinkState` + `machine.displayName` vào `errorText`.
- Flow: 1) bấm Yes trên pane máy B; 2) lệnh lỗi; 3) snackbar "Mac mini: relay không thấy máy này (Remote đang tắt trên máy tính)" + nút Thử lại; 4) bấm Xem trạng thái mở sheet chẩn đoán đường nối; 5) khi nối lại, tự gửi lại lệnh nếu người dùng chọn.
- Dữ liệu có sẵn: `LinkState.reason` (`remote/link_state.dart:14-25`), `LinkState.retryIn`, `latencyProvider`, `reasonLabel`; mã lỗi desktop `denied/busy/rate/proto` ở `ui/commands.dart`.
- Công sức: S ; Rủi ro / xung đột nguyên tắc: thấp. Phải đồng bộ với bản sửa desktop để chip Home phản ánh đúng "ready nhưng pane không gửi được". Không lộ nội dung phiên.
- Gợi ý mockup: màn pane Codex với bottom sheet "Mac mini chưa nhận lệnh" có 3 dòng lý do màu theo mức (mạng, relay, máy), nút Thử lại lớn màu accent và dòng nhỏ "đường nối: relay, 180 ms".

## A2 Hai máy cùng tên bị gộp vào "Trùng lặp"
- Loại: UX
- Vấn đề: `groupMachines` gom theo `m.name` và chỉ giữ 1 máy đang ready, máy còn lại rơi vào mục "Trùng lặp" (`app/home_groups.dart:11-29`). Hai máy thật cùng hostname (vd "MacBook-Pro" ở nhà và ở công ty) sẽ bị coi là ghép trùng, máy thứ 2 bị ẩn dưới mục phụ (`app/home_page.dart:76-82`).
- Đề xuất: chỉ coi là trùng khi cùng `machine_id` hoặc cùng public key; còn lại hiển thị cả hai và tự thêm hậu tố nhận diện (IP cuối, hệ điều hành, thời điểm ghép). Mục "Trùng lặp" chỉ chứa bản ghép cũ của cùng một máy.
- Flow: 1) ghép máy thứ 2 cùng tên; 2) Home hiện 2 thẻ "MacBook-Pro (Win, ghép 12/12)"; 3) giữ lâu để đặt tên riêng (đã có `renameMachine`); 4) bản ghép cũ cùng key mới gom.
- Dữ liệu có sẵn: `Machine.id/name/alias/pairedAt` (`remote/machines.dart`), `hello` có thể mang hệ điều hành.
- Công sức: S ; Rủi ro: gom nhầm hoặc tách nhầm. Cần có định danh ổn định từ desktop (id đã băm), không dựa vào tên.
- Gợi ý mockup: Home hai thẻ cùng tên, mỗi thẻ có nhãn phụ nhỏ "Windows, nhà" và "macOS, công ty", chip LAN xanh và chip Relay xám.

## A3 Không chuyển máy được khi đang ở trong Workspace; theme và ngôn ngữ đổi theo máy
- Loại: UX
- Vấn đề: Workspace, Monitor, Inbox đều khoá theo 1 `machineId` (`ui/workspace/inbox_page.dart:46`, `ui/workspace/workspace_page.dart:22-28`); muốn sang máy khác phải thoát về Home. Ngoài ra `activeMachineProvider` là 1 giá trị duy nhất và nó quyết định theme + locale (`ui/ui_providers.dart:55-76`), nên mở máy B là cả app đổi màu theo bảng màu của máy B.
- Đề xuất: thêm bộ chọn máy ở header Workspace (chip "Dev PC v" như bộ chọn pane ở `shots/05-pane-asked.png`) kèm số chờ của máy khác; để app dùng theme riêng của điện thoại mặc định, chỉ theo máy khi bật "Theo desktop".
- Flow: 1) đang ở Dev PC; 2) bấm chip máy; 3) sheet liệt kê máy kèm số "cần bạn"; 4) chọn máy, giữ nguyên tab đang mở; 5) theme không đổi.
- Dữ liệu có sẵn: `machinesProvider`, `linkProvider(id)`, `workspaceModelProvider(id)` (đếm chờ), `viewPrefsProvider.theme`.
- Công sức: M ; Rủi ro: giữ nhiều bundle kết nối cùng lúc tốn pin; chỉ mở nền nối cho máy đang chọn, máy khác dùng số liệu từ push.
- Gợi ý mockup: header Workspace có chip tên máy với chấm trạng thái, bottom sheet hiện 3 máy, mỗi máy một dòng "Dev PC, LAN, 1 cần bạn" và một badge đỏ cho máy offline.

## A4 Thanh phím điều hướng bị cắt, phím mũi tên nằm ngoài màn hình
- Loại: UX
- Vấn đề: `input_bar.dart:47-86` xếp 11 phím trong 1 ListView ngang; trong `shots/05-pane-asked.png` phím `^C` đã bị cắt ở mép phải, mũi tên và Enter hoàn toàn khuất, trong khi menu Claude cần đúng các phím này. Font terminal tự co để vừa số cột desktop (`ui/terminal/terminal_surface.dart:31-40`) nên chữ rất nhỏ khi desktop rộng, và nửa dưới màn hình trống.
- Đề xuất: đặt cụm D-pad (mũi tên + Enter) cố định bên phải, các phím Esc / Tab / Ctrl / Alt cuộn bên trái; thêm chạm 2 ngón để phóng to chữ (không đổi số cột), nhớ cỡ chữ theo pane; khi menu đang hiện, ưu tiên chip Yes / No thay vì thanh phím.
- Flow: 1) mở pane đang hiện menu; 2) chip Yes / No ở trên, D-pad cố định ở dưới; 3) chụm ngón mở rộng chữ; 4) kéo ngang để xem thêm cột.
- Dữ liệu có sẵn: `TerminalKey` (`input_bar.dart`), `terminalFitFont`, `terminalMinFont`, `sticky_modifiers.dart`.
- Công sức: S-M ; Rủi ro: phóng to làm tràn ngang, phải có cuộn ngang chỉ trong vùng terminal (không vi phạm "không cuộn ngang trang").
- Gợi ý mockup: pane terminal tối với dòng chip Yes / Always / No ở trên, thanh dưới trái là Esc Tab Ctrl Alt, bên phải cụm 4 mũi tên hình chữ thập + nút Enter.

## A5 Banner offline chỉ nói "dữ liệu lúc 09:30", không có đếm ngược, không có đường nối
- Loại: UX
- Vấn đề: `OfflineNotice` (`ui/workspace/offline_notice.dart:24-34`) hiện tiêu đề + nút Retry, dòng lý do chỉ có khi `reasonLabel` khác rỗng; ở `shots/04-workspace-offline.png` banner chỉ có "Computer offline, data from 09:30". Trạng thái `retryIn` và `attempt` có trong `LinkState` (`remote/link_state.dart:28-36`) nhưng không thấy trên banner. Pane vẫn mở được và xem 1 ảnh tĩnh, nhưng không biết ảnh cũ bao lâu.
- Đề xuất: banner 2 dòng: lý do cụ thể + "thử lại sau 12 giây (lần 3)"; ảnh pane cũ phủ nhãn "cũ 14 phút"; sau 5 phút tự gợi ý "Nhắc tôi khi máy online".
- Flow: 1) máy rớt mạng; 2) banner hiện lý do, đếm ngược; 3) pane đã lưu có nhãn tuổi dữ liệu; 4) bấm "Nhắc tôi" thì khi `ready` trở lại có thông báo 1 lần.
- Dữ liệu có sẵn: `LinkState.reason/retryIn/attempt`, `updatedAt` của cache (`remote/cache.dart`).
- Công sức: S ; Rủi ro: thấp. Đếm ngược cập nhật mỗi giây phải dùng 1 timer UI, không rebuild cả cây.
- Gợi ý mockup: banner xám có icon mây gạch chéo, dòng 1 "Dev PC offline, dữ liệu 14 phút trước", dòng 2 "Remote đang tắt trên máy tính, thử lại sau 12 s", nút Thử lại và nút Nhắc tôi.

## A6 Inbox không nói máy nào và cắt câu lệnh cần duyệt
- Loại: UX
- Vấn đề: dòng Inbox ghi "claude-code-monitor, Bash: flutter test --c..." bị cắt (`shots/08-inbox.png`, `ui/workspace/inbox_page.dart`); khi ghép nhiều máy, Inbox là danh sách theo 1 máy (`inbox_page.dart:46`) nên 2 máy có cùng tên project sẽ lẫn. Người dùng có thể bấm duyệt trong thông báo (nút menu `local_notifier.dart:53`) mà chưa thấy toàn bộ câu lệnh.
- Đề xuất: mỗi dòng có nhãn máy khi >= 2 máy; chạm giữ hoặc mũi tên mở rộng để xem đủ lệnh; nút duyệt ngay trên dòng cho trường hợp lệnh ngắn đã hiện hết, lệnh dài bắt mở rộng trước (danger guard đã có ở `security/danger_rules.dart`).
- Flow: 1) mở Inbox; 2) dòng "Dev PC / claude-code-monitor" có chevron; 3) mở rộng thấy lệnh đầy đủ; 4) bấm Yes ngay trong dòng.
- Dữ liệu có sẵn: `InboxRow` (`ui/model/inbox_model.dart`), `menu` trong `PushNotice`, `danger_rules.dart`.
- Công sức: S ; Rủi ro: ngoại lệ 6 (người bấm mới gõ phím) vẫn giữ; không tự duyệt.
- Gợi ý mockup: dòng Inbox mở rộng, khung mono hiện lệnh `flutter test --concurrency=4 apps/mobile`, 3 nút Yes / Yes always / No, nhãn máy "Dev PC" ở góc.

## A7 Thông báo không ghi tên máy khi ghép nhiều máy
- Loại: UX
- Vấn đề: `PushNotice` giữ `machine` (id) chỉ để gom tag (`push/push_notice.dart:36-61`), tiêu đề thông báo lấy theo agent / session; hai máy cùng chạy `claude-code-monitor` cho 2 thông báo giống hệt. Kênh thông báo cũng chung 1 channel.
- Đề xuất: thêm subtext = tên máy khi có >= 2 máy; mỗi máy một nhóm (group key) để tóm gọn, và bật/tắt thông báo từng máy trong Settings.
- Flow: 1) 2 máy cùng có agent chờ; 2) shade hiện 2 nhóm "Dev PC (2)" và "Mac mini (1)"; 3) giữ lâu thông báo chọn "Tắt máy này 1 giờ"; 4) chạm mở đúng pane của đúng máy.
- Dữ liệu có sẵn: `machine` id trong payload (`push_notice.dart:63-66`), `Machine.displayName`.
- Công sức: S ; Rủi ro: tên máy hiển thị trong thông báo màn khoá: dùng alias do người dùng đặt, theo công tắc "Include content" (ngoại lệ 8).
- Gợi ý mockup: notification shade Android với 2 nhóm thông báo, tiêu đề nhóm là tên máy và biểu tượng LAN / relay.

## Phần 2. Chức năng mới (8 mục)

## A8 Hộp thư chung mọi máy (Home triage)
- Loại: Tính năng
- Vấn đề: hiện chỉ xem được Inbox và Queue từng máy (`ui/workspace/inbox_page.dart:46`); chip "cần bạn" ở Home chỉ đếm (`app/machine_card.dart:178-190`). Khác G1 cũ: G1 là hàng đợi 1 máy, mục này gộp nhiều máy.
- Đề xuất: tab "Tất cả" ở Home: gộp mọi dòng chờ của mọi máy, sắp theo độ khẩn (permission, question, error, done chưa xem), mỗi dòng có tên máy, mở thẳng pane của đúng máy.
- Flow: 1) mở app; 2) Home có dải "5 việc chờ bạn" ở trên danh sách máy; 3) chạm mở danh sách gộp; 4) trả lời tại chỗ hoặc mở pane; 5) tự trừ khỏi đếm.
- Dữ liệu có sẵn: `workspaceModelProvider(id).inboxRows` cho từng máy, `waiting_sink.dart` đã gom số chờ cho widget / tile.
- Công sức: M ; Rủi ro: cần nối nền nhiều máy; dùng cache + push, không giữ đủ kết nối. Không tự trả lời, theo ngoại lệ 6.
- Gợi ý mockup: màn Home có dải cam "5 đang chờ bạn" trên cùng, bên dưới list 3 hàng với nhãn "Dev PC", "Mac mini", biểu tượng bàn tay chờ.

## A9 Bộ chuyển máy nhanh (chip + vuốt)
- Loại: Tính năng
- Vấn đề: xem A3. Là phần tính năng: nối nền thông minh cho máy chọn gần nhất.
- Đề xuất: chip tên máy ở header, vuốt ngang ở mép để đổi máy, nhớ tab cuối của từng máy; widget Quick Settings và home widget (đã có) chạm vào mở đúng máy có việc chờ.
- Flow: 1) chip ở header; 2) vuốt sang máy kế; 3) tab và pane cuối tự khôi phục; 4) badge đỏ trên chip khi máy khác có việc chờ.
- Dữ liệu có sẵn: `activeMachineProvider`, `machineViewProvider`, `WaitingStore.kt` (widget).
- Công sức: M ; Rủi ro: theme theo máy (tách ra theo A3); pin.
- Gợi ý mockup: header với chip "Dev PC" + chấm đỏ nhỏ ở bên cạnh một chip thứ hai "Mac mini 2" dạng đang thu gọn.

## A10 Chia sẻ vào session (Android share sheet)
- Loại: Tính năng
- Vấn đề: không có `ACTION_SEND` trong `android/app/src/main/AndroidManifest.xml` (chỉ MAIN và VIEW, dòng 36-43). Gửi ảnh chỉ làm được từ ô chat (`ui/chat/chat_media.dart`), không từ app khác.
- Đề xuất: đăng ký app làm đích chia sẻ cho text, URL, ảnh, file log; chọn máy rồi session đích, nội dung chèn vào ô nhập chưa gửi (người dùng bấm gửi); ảnh đi qua luồng upload hiện có (`media/image_upload.dart`, đã có mask / giới hạn).
- Flow: 1) từ Chrome / Gallery bấm Chia sẻ; 2) chọn Orrery; 3) chọn máy và pane; 4) xem trước, bấm Chèn; 5) vào chat với nội dung đã chèn.
- Dữ liệu có sẵn: `media_flow.dart`, `image_prep.dart`, `pane_picker.dart`, `pane_link.dart` (deep link).
- Công sức: M ; Rủi ro: ngoại lệ 7 (điện thoại gõ vào pane, gửi qua kênh E2E) đã bao quát; link dán chỉ chèn, không submit; cần lọc bí mật trước khi gửi (xem `clip_sync` có kiểu `secret`).
- Gợi ý mockup: sheet "Gửi tới Orrery" liệt kê máy và pane, ô xem trước ảnh + dòng chữ "Chưa gửi, bấm Chèn".

## A11 Duyệt diff, comment từng dòng gửi cho agent
- Loại: Tính năng
- Vấn đề: viewer diff đã có (`ui/viewers/diff_view.dart`, `diff_page.dart`) và có stage / commit (`changes_page.dart`), nhưng chỉ đọc, không phản hồi lại agent. Dev rời bàn muốn nói "dòng này sai, sửa lại" mà phải tự gõ đường dẫn.
- Đề xuất: chạm dòng diff để thêm comment ngắn (giọng nói hoặc gõ), gom vào 1 "Review"; bấm Gửi thì tạo 1 prompt có `file:line` chèn vào pane agent đang sửa; người dùng bấm gửi cuối.
- Flow: 1) mở Changes của project; 2) chạm dòng + để lại comment; 3) lặp lại, thanh dưới hiện "3 comment"; 4) bấm Gửi cho agent; 5) prompt chèn vào ô nhập của pane.
- Dữ liệu có sẵn: `ChangeEntry`, `diff_view.dart`, `chat_composer.dart` (chèn prompt), dictation.
- Công sức: M ; Rủi ro: ngoại lệ 7 (điện thoại gõ prompt, gửi ngay) đã có; ghi rõ "chưa gửi" để không nhầm với tự động.
- Gợi ý mockup: màn diff có hai dòng xanh / đỏ, một bong bóng comment dưới dòng đỏ, thanh dưới "3 comment, Gửi cho Claude".

## A12 Chế độ đi ngủ + bản tin buổi sáng (theo lịch)
- Loại: Tính năng
- Vấn đề: chỉ có tạm dừng 1 giờ (`push/push_pause.dart:9`) và "đi vắng" khi mở app (`ui/away/`); đêm đến thông báo vẫn đổ, sáng thì không có tổng hợp chủ động.
- Đề xuất: lịch giờ yên lặng (vd 23:00 đến 07:00) tắt chuông nhưng vẫn ghi lại, ngoại lệ "chờ quyền, lỗi" tùy chọn bật chuông; 07:00 gửi 1 thông báo bản tin "đêm qua: 4 xong, 1 lỗi, 2 chờ bạn" (tính từ `AwaySummary`, không gọi LLM).
- Flow: 1) Settings, bật Chế độ đi ngủ; 2) đặt giờ và ngoại lệ; 3) ban đêm chỉ im lặng ghi nhận; 4) sáng nhận bản tin 1 thông báo; 5) chạm mở thẳng thẻ "Từ lúc bạn đi vắng".
- Dữ liệu có sẵn: `remote/away_summary.dart`, `push_pause.dart`, `push_notice.dart` (kind), `WaitingStore.kt`.
- Công sức: M ; Rủi ro: tuân thủ ngoại lệ 8 (push masked, 120 ký tự); không thêm token đếm. Cần AlarmManager chính xác, xin quyền `SCHEDULE_EXACT_ALARM` hoặc dùng WorkManager.
- Gợi ý mockup: màn Settings "Đi ngủ" với 2 công tắc giờ 23:00 / 07:00, hàng ngoại lệ "Vẫn báo khi chờ quyền", và preview thông báo bản tin sáng.

## A13 Nút "Dừng" trên thông báo agent đang chạy
- Loại: Tính năng
- Vấn đề: thông báo ongoing `running` hiện không có action (`push/local_notifier.dart:34-70`, nhánh cuối trả `const []`). Agent chạy sai hướng thì phải mở app, tìm pane, gõ Esc.
- Đề xuất: action "Dừng (Esc)" cho thông báo đang chạy, bấm mở màn xác nhận 1 chạm (qua `danger_guard`) rồi gửi Esc vào đúng pane; có hoàn tác bằng cách nhắc lại prompt cuối.
- Flow: 1) agent chạy sai, thông báo ongoing hiện; 2) bấm Dừng; 3) mở khoá vân tay nếu app lock; 4) xác nhận, gửi Esc; 5) thông báo đổi thành "Đã dừng".
- Dữ liệu có sẵn: `menuActionId`, `payloadWithAction` (`local_notifier.dart:25-32`), `security/danger_rules.dart`, `ui/terminal/input_bar.dart` (TerminalKey.escape).
- Công sức: S ; Rủi ro: ngoại lệ 6 / 7 (người bấm mới gõ); chặn bấm nhầm ở màn khoá bằng yêu cầu mở khoá.
- Gợi ý mockup: thông báo Android mở rộng "Claude đang chạy 14 phút, Edit terminal_pane.dart" kèm 2 nút "Mở" và "Dừng".

## A14 Chế độ đọc terminal: tìm, chọn, copy, thu gọn log
- Loại: Tính năng
- Vấn đề: terminal bị co chữ để khớp cột desktop (`terminal_surface.dart:31-40`), không thấy phần tìm hoặc chọn text trong `ui/terminal/` (chưa có thành phần tìm kiếm; cần kiểm lại khi làm). Chat view (`ui/chat/`) giúp đọc nhưng chỉ khi `chatEnabled`.
- Đề xuất: nút "Đọc" ở header pane mở bản text reflow theo chiều rộng điện thoại (từ lịch sử PTY / transcript đã mask), có tìm, chọn, copy, nhảy tới lỗi gần nhất; không đổi PTY thật.
- Flow: 1) mở pane; 2) bấm Đọc; 3) văn bản tự xuống dòng, lỗi tô đỏ; 4) tìm từ khoá, chạm giữ để copy; 5) quay lại terminal 1 chạm.
- Dữ liệu có sẵn: `PtyHandle.tail` (`ui/machine_api.dart:44`), `pty_snapshot.dart`, `chat_markdown*.dart`, `mask.rs` phía desktop.
- Công sức: M-L ; Rủi ro: ANSI reflow khó chính xác; chỉ hiện bản đã mask, không lộ secret (quy tắc cứng). Có thể lùi về chỉ xem 2 000 dòng cuối.
- Gợi ý mockup: màn "Đọc" nền sáng, chữ mono tự xuống dòng, dòng lỗi nền đỏ nhạt, thanh tìm ở trên "flutter test", nút Copy dạng chip nổi.

## A15 Mặt đồng hồ Wear OS (tile + complication)
- Loại: Tính năng
- Vấn đề: thông báo Android có action đã tự phản chiếu lên đồng hồ, nhưng không có glanceable "bao nhiêu việc chờ" riêng và không trả lời menu từ tile.
- Đề xuất: tile Wear OS hiện số chờ + 1 session đầu và nút Yes / No cho menu 2 lựa chọn; complication chỉ số chờ. Dữ liệu lấy từ `WaitingStore` qua Data Layer.
- Flow: 1) đồng hồ hiện complication "3"; 2) chạm mở tile; 3) thấy menu "Bash: flutter test" với Yes / No; 4) bấm, đồng hồ báo đã gửi; 5) khoá cổ tay thì yêu cầu xác nhận trên điện thoại.
- Dữ liệu có sẵn: `android/.../WaitingStore.kt`, `WaitingPushReceiver.kt`, `OrreryWidgetProvider.kt`.
- Công sức: L (module Wear riêng, build thêm, nằm ngoài Flutter) ; Rủi ro: ngoại lệ 6 (người bấm); phải qua điện thoại làm cầu E2E, đồng hồ không giữ khoá ghép. Ưu tiên thấp.
- Gợi ý mockup: mặt đồng hồ tròn tối, vòng số "3" màu vàng ở giữa, dưới là tên "Fix PTY resize" và 2 nút Yes / No dạng viên thuốc.

## Style app (để gen mockup)

Nguồn: `lib/ui/theme/orrery_colors.dart`, `orrery_shape.dart`, `orrery_theme.dart`, ảnh `apps/mobile/shots/01, 04, 05, 08`.

- Phong cách: Apple HIG tinh gọn, dày vừa phải nhưng thoáng, không gradient, không blur, không đổ bóng nặng; thẻ trắng viền mảnh xám nhạt, nền xám rất nhạt.
- Màu light: canvas `#F3F3F6`, surface thẻ `#FFFFFF`, raised `#ECECF1`, chữ chính `#17171C`, chữ phụ `#55555F`, viền `#17171C` alpha 9%. Accent cam đất `#BD5128` (nút chính, tab đang chọn, FAB), chip chọn nền `#F6DCCF`.
- Màu dark: canvas `#000000`, surface `#08080A`, raised `#0D0D10`, control `#16161A`, chữ `#ECECF1`, accent `#E8835D`.
- Màu trạng thái (chip viền mảnh + nền nhạt + icon + chữ): working `#B02F00` (light) / `#F5A524` (dark), waiting "Chờ bạn" `#7F5500` / `#F7D046`, done `#1B6F30` / `#4CC38A`, error `#C4001A` / `#FF6B6B`, idle xám `#61616C`, info `#0B5CAD`. Agent: Claude `#C15F3C`, Codex tím `#6A4FC9`, Shell xanh ngọc `#0F7F78`.
- Terminal "well": nền gần đen `#18181C`, chữ `#E5E5EA`, font mono tự đóng gói `OrreryMono`, ANSI đủ màu (xanh lá cho dấu tích, tím cho Codex).
- Font: sans hệ thống kiểu Roboto (tiêu đề to đậm, tiêu đề màn khoảng 34 px đậm, nhãn mục IN HOA nhỏ đậm màu xám); mono cho terminal và lệnh.
- Bo góc: thẻ 10, nút / control 8, inner 6, chip dạng viên thuốc (pill) bo tròn hết cỡ; vùng chạm 44; gap 8; lề trang 16.
- Mật độ: thẻ cao khoảng 90-190 px, 1 cột, chip trạng thái ở dưới tên; icon Material rounded nét mảnh; không cuộn ngang trang.
- Điều hướng: AppBar tiêu đề trái lớn; thanh dưới 4 tab (Workspace, Monitor, Inbox, Settings) icon + chữ, tab chọn màu accent có vạch ngắn phía trên, badge tròn vàng nâu có số; FAB mở rộng màu accent ("Pair a computer").
- Nút chính: nền accent đặc, chữ trắng đậm, bo 8; nút phụ: nền trắng viền xám; hành động Yes màu accent, No / Esc trắng viền.
- Chuyển động: spring nhẹ 210-300 ms, pulse 1,2 s cho trạng thái đang chạy.
- Ngôn ngữ UI: vi hoặc en, chuỗi ngắn, trạng thái luôn có icon + chữ + màu, không chỉ màu.
