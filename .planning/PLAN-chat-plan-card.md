# PLAN: thẻ cuối lượt chat (bước + file đã đổi + subagent)

Ngày 2026-12-21. Nguồn dữ liệu đã xác minh: `docs/claude-code-integration.md` §11ax, `docs/codex-integration.md` §10.
Chỉ mô tả hành vi, không chép UI Claude desktop. Không comment trong code (rule chủ nhân).

## 1. Mục tiêu

Cuối mỗi lượt trong pane chat (và dòng Inbox) hiện 1 thẻ gồm:
1. Danh sách bước: `pending` / `in_progress` / `completed`, bước đang chạy có nhãn present continuous.
2. Dòng "N subagents working" khi có subagent `running` của session đó.
3. Khối "Changed N files +a -r".

Zero token: chỉ đọc transcript đã có, không gửi prompt (core principle giữ nguyên, không cần exception mới).

## 2. Kết quả xác minh (tóm tắt, chi tiết trong docs)

| Phần thẻ | Nguồn | Trạng thái |
|---|---|---|
| Bước Claude | `tool_use` `TodoWrite` (`input.todos[{content,status,activeForm}]`, gửi cả list mỗi lần) và `TaskCreate` / `TaskUpdate` (`subject`, `description`, `activeForm`, status, id) | Chỉ thấy trong định nghĩa tool của binary 2.1.348. **Chưa thấy dòng thật nào trong 100% transcript máy này**, thư mục `~/.claude/todos`, `~/.claude/tasks` không tồn tại. Chưa có golden thật |
| Bước Codex | `update_plan` (`plan[{step,status}]`, `explanation`) | **Chưa thấy** trong 177 rollout (0.163.0). Không làm phần Codex cho tới khi có rollout thật |
| Bước Claude desktop (Code tab) | `tool_use` `mcp__ccd_turn__update_plan`: `{intro, items[{content,status}], scope}` gửi cả list; `{advance:true}` (xong bước in_progress, mở bước pending kế); `{done:[n], start:n}` (1-based). Kết lượt: `mcp__ccd_turn__wrap_up {recap, ask?, actions?}` | **Đã thấy** (main kiểm 21/12): 4 transcript máy này, 22 `items`, 26 `advance`, 16 `done`. Phải dựng lại state bằng cách phát lại delta theo thứ tự trong session. Đây là nguồn chính của thẻ chủ nhân chụp; golden lấy từ transcript thật (đã mask) |
| Subagent đang chạy | cây Agent hiện có (`Agent` tool_use, `async_launched`, `<task-notification>`) | Đã có, chỉ đếm node `running` |
| File đổi | `chat/claude.rs::edits_of`, `chat/codex.rs:170`, `Body::Files` đã có trong chat | Đã có, nhưng số +/- là số dòng của text edit, không phải git diff |

Hệ quả: khối "Changed files" và dòng subagent gần như làm lại bằng dữ liệu có sẵn; phần mới thật sự là **Plan**. Thứ tự làm nguồn plan: `mcp__ccd_turn__update_plan` trước (có dữ liệu thật), `TodoWrite` / `Task*` sau, Codex hoãn. `wrap_up.recap` có thể hiện thành dòng tóm tắt cuối thẻ (mask, max 300 ký tự); `ask` / `actions` chỉ hiển thị, không bấm được (không gửi gì vào session).

## 3. Quyết định thiết kế

- **Không thêm event protocol mới ở bước đầu.** Chat pane đã stream `Item` có `rev` (`core-transcript/src/chat/mod.rs`), nên plan là 1 loại `Body` mới. Event `plan.updated` / `turn.files` (shared `types.ts`) chỉ thêm khi phone / Inbox cần đẩy realtime (WP-5, tuỳ chọn). Lý do: tránh 2 đường dữ liệu cho cùng 1 thứ.
- **Body mới:** `Body::Plan { source: &'static str (todo|task|codex), items: Vec<PlanItem>, more: u64 }`, `PlanItem { id: Option<String>, text: String, active: Option<String>, status: PlanStatus }`, `PlanStatus = Pending | InProgress | Completed | Unknown`. Status lạ -> `Unknown` (hiện như pending, không đoán).
- **Merge theo lượt:** mỗi lượt giữ đúng 1 `Body::Plan` (id ổn định theo `turn`), cập nhật tại chỗ và `bump()` rev, không tạo item mới cho mỗi lần gọi.
  - `TodoWrite`: thay nguyên list.
  - `TaskCreate`: thêm bước; `TaskUpdate`: đổi theo id (id lấy từ `tool_result` của `TaskCreate`; định dạng chưa thấy, **cần golden thật**, nếu không đọc được id thì bỏ `TaskUpdate` và ghi `Unknown`, không ghép theo thứ tự).
  - List sống qua nhiều lượt (Claude giữ todo list cả session): thẻ lượt sau lấy list cuối của session, bước `completed` thu gọn.
- **Thẻ cuối lượt là view model, không phải item transcript:** `core-vm` ghép `{plan?, subagents_running: u32, files?}` khi lượt kết thúc (`TurnEnd`) và khi đang chạy (live).
- **Số +a -r:** `Body::Files` giữ số từ text edit và đánh dấu `approx: true`. Chỉ hiện số "chuẩn" khi có `git diff --numstat` (tái dùng `core-desk/src/preview/changes.rs::parse_numstat`, chạy 1 lần khi lượt xong, timeout 20s như hiện có, không poll). Chưa có git hoặc repo ngoài -> hiện số approx kèm dấu "~", hoặc chỉ số file. Không bịa số.
- **Sanitize:** text bước có thể chứa secret / đường dẫn. Qua `Clean::line` (`core-transcript/src/mask.rs`) với max 160 ký tự mỗi bước, `activeForm` max 80. Max 30 bước, dư ghi `more`. Không đưa `description` của `TaskCreate` ra ngoài (nội dung dài), chỉ `subject`. `metadata` bỏ.
- **Win:** dùng chung core (`core-transcript` + `core-vm`); máy khác làm UI GPUI. Không đặt logic trong Swift.

## 4. Nơi sửa

| Lớp | File |
|---|---|
| Parse Claude | `apps/core/crates/core-transcript/src/chat/claude.rs` (nhánh `Some("tool_use")` thêm `TodoWrite` / `TaskCreate` / `TaskUpdate`; `tool_results` lấy id task) |
| Builder + Body | `core-transcript/src/chat/mod.rs` (`Body::Plan`, `Builder::plan`, `to_json`, `kind` = "plan"); file mới `chat/plan.rs` giữ logic merge (file `mod.rs` đã 17.7K, giữ ≤ 400 dòng) |
| Parse Codex | `chat/codex.rs` chỉ sau khi có rollout thật |
| Count subagent | `core-vm` đã có cây Agent (`entities/kinds.rs`, `entities/peers.rs`); thêm hàm đếm `running` theo session |
| View model | `core-vm/src/chat/model.rs` (parse `"plan"` cạnh `"tools"` / `"files"` dòng 165-172, `ChatBody::Plan`), `view.rs` thêm `turn_card()` |
| FFI | `ffi-swift/src/vm_dto/` DTO `PlanItemDto`, `TurnCardDto` (cạnh `frame.rs`) |
| Mac UI | `apps/mac/Sources/FeatureWorkspace/Views/ChatView.swift` (100 dòng, đang là sample; thẻ là file mới `ChatTurnCard.swift`), Inbox `FeatureInbox/Model/InboxBuilder.swift` dòng tóm tắt "2/5 bước" |
| i18n | `ui-base/i18n/{en,vi}.json`: nhãn bước, "N subagents working", "Changed N files" |
| Docs / index | `.code_index/` module chat, `_meta.md`; `node scripts/index-check.mjs` |

UI thẻ: status = icon + chữ + màu (rule), token màu theo `.planning/COLOR-SYSTEM.md`, không cuộn ngang, bước dài xuống dòng, danh sách > 8 bước thu gọn "còn M bước" bấm mở. Chưa xong thì shimmer đúng kích thước thẻ.

## 5. Test

- Golden `core-vm/tests/golden/chat_plan_*`: (a) TodoWrite 3 lần liên tiếp -> 1 item, rev tăng; (b) status lạ; (c) > 30 bước; (d) bước chứa secret bị mask; (e) TaskCreate + TaskUpdate (chỉ làm khi có dòng thật); (f) lượt hủy giữa chừng giữ bước `in_progress` hiển thị đúng stale.
- Unit `core-transcript/src/chat/tests.rs`: tolerant với `input` thiếu field, `todos` không phải mảng.
- Fixture dựng bằng `node scripts/demo-fixture.mjs` thêm session có TodoWrite; **fixture tự viết theo định nghĩa binary, ghi rõ là synthetic** tới khi có transcript thật.
- `npm run qa`, `cargo test --locked -j 4` (`apps/core`), tự chạy bởi chủ nhân nếu cần build (rule không tự build).

## 6. Gói việc (WP)

| WP | Việc | Model | Phụ thuộc |
|---|---|---|---|
| WP-0 | Lấy 1 transcript thật có `TodoWrite` / `TaskCreate` (chủ nhân chạy session dùng tool đó, hoặc bật tool trên máy khác) và 1 rollout Codex có `update_plan`; sửa lại docs §11ax / §10 theo dòng thật | haiku (khảo sát) | chủ nhân |
| WP-1 | Core: `Body::Plan`, `chat/plan.rs`, parse Claude, mask / giới hạn, golden + unit | sonnet; **opus review** phần mask + id task | WP-0 cho phần Task*; TodoWrite làm ngay |
| WP-2 | `core-vm`: `ChatBody::Plan`, đếm subagent running, `turn_card()`, numstat khi lượt xong (cờ approx) | sonnet | WP-1 |
| WP-3 | FFI DTO mac + i18n en/vi | haiku (cơ học) | WP-2 |
| WP-4 | Mac UI: `ChatTurnCard`, Inbox dòng bước; wireframe HTML trước (rule frontend) | sonnet | WP-3 |
| WP-5 | (tuỳ chọn) event `plan.updated` + `turn.files` cho phone / relay, role `view` thấy bước đã mask | sonnet; opus review vì chạm remote | WP-2 |
| WP-6 | Codex `update_plan` | sonnet | WP-0 có rollout thật |

WP-1 phần TodoWrite có thể bắt đầu mà không chờ WP-0 (cấu trúc đã rõ từ binary), nhưng golden chỉ "chốt" sau WP-0.

## 7. Rủi ro

- Máy này chưa từng sinh `TodoWrite` / `TaskCreate`: sai lệch field so với binary sẽ chỉ lộ khi có session thật. Parser phải tolerant, thiếu field -> bỏ bước, không lỗi.
- Số +a -r approx lệch git: luôn gắn nhãn approx, không so sánh với git ở UI.
- Chat Mac `ChatView` hiện là sample (100 dòng), nối vào stream chat thật có thể là việc riêng (kiểm trước WP-4).

## 8. Câu hỏi cần chủ nhân chốt

1. Có làm Plan Codex không, khi chưa có rollout thật (đề xuất: hoãn WP-6)?
2. Thẻ hiện ở đâu: chỉ pane chat, hay thêm dòng "2/5 bước" ở Inbox + phone?
3. Số +a -r: chấp nhận số approx từ text edit (có dấu "~") hay chỉ hiện khi có git numstat?
4. List todo sống qua nhiều lượt: thẻ lượt sau lặp lại list hay chỉ hiện ở lượt vừa cập nhật?
5. Phone (role `view`) có được thấy text bước (đã mask) không, hay chỉ "2/5"?
6. Cho phép WP-0: chủ nhân tự chạy 1 session Claude có dùng TodoWrite để lấy dòng thật?

## 9. Chủ nhân chốt 21/12 (theo đề xuất của main)

1. Thẻ hiện ở mọi lượt có plan trong lịch sử chat (không chỉ lượt cuối).
2. File theo lượt (`tool.span` / `Body::Files`), số +/- là số dòng của edit, hiện kèm dấu `~`.
3. Bấm chip Inbox nhảy tới thẻ trong pane.
4. Codex hoãn tới khi có rollout `update_plan` thật.
5. Phone (role `view`) chỉ thấy "3/6 bước", không thấy text bước.
6. `wrap_up.recap` hiện cuối thẻ (mask, max 300 ký tự), chỉ xem; `ask` / `actions` không bấm được, không gửi gì vào session.
Nguồn làm trước: `mcp__ccd_turn__update_plan` (+ `wrap_up`), sau đó `TodoWrite` / `TaskCreate` / `TaskUpdate`.

Hợp đồng DTO (core-vm ChatBody, FFI): `Body::Plan { items: [{ text, status: done|active|pending }], done: u32, total: u32, source: desktop|todo|task, recap: Option<String>, subagents_running: u32 }`. Text đã mask, max 30 bước, 160 ký tự / bước.
