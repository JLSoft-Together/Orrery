# Làm việc trọn trong Chat: kế hoạch cho từng agent

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Khung Chat trên Mac và Windows đủ để làm trọn một lượt việc với Claude hoặc Codex: đọc, gửi, trả lời, cho phép, dừng.

**Architecture:** Mọi luật an toàn (đọc màn hình, gửi, trả lời, dừng) nằm trong `host-core/src/services/chat`, lộ ra ngoài qua một đối tượng `ChatLink` sống đúng bằng thời gian Chat hiện trên màn hình. Hội thoại vẫn đi qua kênh `ccm:chat`; phần ghép hội thoại và tin chờ nằm ở `core-vm/src/chat`. Hai app chỉ vẽ và gọi `ChatLink`; Mac đi qua `ffi-swift`.

**Tech Stack:** Rust, GPUI, SwiftUI, uniffi, XCTest.

**Spec:** `docs/superpowers/specs/2026-12-30-desktop-chat-design.html` (đã duyệt). Agent đọc cả spec, phần Hợp đồng dưới đây và phần của mình.

## Tóm tắt cho chủ nhân

| Agent | Việc | Mã task |
|---|---|---|
| Điều phối (phiên này) | Thử thật, ghi ngoại lệ, chốt hợp đồng, gộp nhánh, xếp lượt build | K1 đến K4 |
| Dev Win | Lõi chung, rồi giao diện Windows | C1 đến C7, W1 đến W3 |
| Dev Mac | Cầu nối Swift, giao diện Mac | M0 đến M4 |
| QA Win | Kiểm lõi và Windows | QW1 đến QW3 |
| QA Mac | Kiểm cầu nối và Mac | QM1 đến QM3 |

```
K1 thử ─ K2 chốt ─┬─ C1 ─ C2 ─ C3 ─ C4 ─ C5 ─ C6 ─ C7 ─(gộp lõi)─ W1 ─ W2 ─ W3 ─┬─ QW3 + QM3 ─ K4
                  └─ M0 ─(C1 đã gộp)─ M1 ─ M2 ───────────(lõi đã gộp)─ M3 ─ M4 ─┘
QW1 theo sau từng task C, QW2 theo sau từng task W; QM1 theo sau M1 và M2, QM2 theo sau M3 và M4.
```

### Cần chủ nhân trước khi bắt đầu

1. **Cho phép build, viết code và commit** trên các nhánh nêu dưới. Hiện vẫn đang "chỉ viết tài liệu".
2. **Cài Xcode đầy đủ và XcodeGen.** Máy này chỉ có Command Line Tools: không có `xcodebuild`, không có `xcodegen`. Thiếu chúng thì không dựng được app Mac, và `swift test` thiếu XCTest. CI hiện cũng không chạy test Swift. Không cài thì Dev Mac và QA Mac không có cách kiểm chứng, nên không khởi động nửa Mac.
3. **Ổ đĩa.** Còn 19 GB lúc viết kế hoạch, chưa tính Xcode. K1 đo sau bản build đầu.
4. **Gộp `fix/pane-select-attach-preview` vào `master`**, vì nó sửa cùng khu vực.
5. **Cho phép K1 dùng một ít token** của Claude và Codex trên session bỏ đi.
6. **Một máy Windows thật** cho QW3. Test của `apps/win` chạy được trên Mac này, nhưng không thay được bản `.exe` thật.

## Global Constraints

- Ngưỡng: tin tối đa 20.000 ký tự; `target` 2.000; plan 8.000; câu trả lời hiện 8.000; tin của bạn hiện 4.000; 30 bước đầu mỗi nhóm; tải thêm 30 mục; cột 736; chữ 14; bong bóng 80%; tối đa 8 Chat được theo dõi.
- Thời gian: hai lần đọc cách ít nhất 100 ms; thử lại tối đa 1 giây; thẻ "chưa đọc được" sau 2 giây; tin chờ báo thiếu sau 10 giây rảnh; nút dừng khóa tối đa 5 giây.
- Không thêm timer nhanh, database, dependency mới. `ChatState` đổi theo tín hiệu của màn hình và session.
- Không bao giờ tự trả lời, tự cho phép, tự gửi lại. Không ghi nội dung tin, câu hỏi, câu trả lời, plan vào log.
- Toast, Inbox, Telegram, điện thoại giữ nguyên hành vi và chữ ký `menu_sig` cũ. Trường JSON mới là tùy chọn; plan không gửi sang điện thoại.
- Không comment trong code. File nguồn tối đa 400 dòng (tên có store/model/reducer/vm: 300 trong crate native và Mac), file test 600, riêng mọi file trong `apps/win` 400. Kiểm bằng `node scripts/native-arch-check.mjs` và `apps/win/tests/arch.rs`.
- Chữ giao diện có đủ `vi` và `en`; màu qua token; trạng thái có icon + chữ + màu; không cuộn ngang; không gradient, blur.
- Golden `core-vm/tests/golden` là spec đóng băng: trường mới phải bỏ qua khi serialize nếu rỗng, để golden cũ không đổi.
- Trước khi sửa: đọc `.code_index/lookup.md` và 1 đến 2 file module. Việc giao diện: nạp skill `frontend-design:frontend-design` và `ui-ux-pro-max:ui-ux-pro-max`.
- `git add` theo tên file, không `git add -A`. Không push, không tạo PR nếu chủ nhân chưa bảo.
- Mỗi lúc chỉ một lệnh build hoặc test nặng (`cargo`, `swift`, `xcodebuild`) trên máy; xin lượt điều phối.

## Review Focus

1. Secret bị terminal ngắt thành hai dòng trong khối xin quyền: bộ che không nhận ra. Phải bỏ nút trả lời, không hiện nửa secret (C3).
2. Câu hỏi bật lên giữa lúc đang dán tin dài: vẫn gửi dấu kết thúc dán, không Enter, báo "chưa gửi"; terminal không bị kẹt ở chế độ dán (C4).
3. Gửi hai tin giống hệt nhau khi agent đang chạy: hai bong bóng khớp với hai tin khác nhau (C7).
4. Pane hẹp làm lựa chọn bị xuống dòng: không được ghép sai nhãn với phím; đọc không chắc thì chỉ mở Terminal (C2).
5. Đổi sang session khác khi tin còn đang gửi: kết quả và việc xóa nháp thuộc đúng session cũ (W2, M3).

## Nhánh và bàn giao

| Nhánh | Worktree | Ai ghi |
|---|---|---|
| `feat/desktop-chat` từ `master` sau khi gộp nhánh fix | cây chính | Điều phối |
| `feat/desktop-chat-win`, `feat/desktop-chat-mac` | `../Orrery-chat-win`, `../Orrery-chat-mac` | Dev |
| `feat/desktop-chat-win-qa`, `feat/desktop-chat-mac-qa` | `../Orrery-chat-win-qa`, `../Orrery-chat-mac-qa` | QA, chỉ file test |

Dev và QA của cùng một máy dùng chung `CARGO_TARGET_DIR` để đỡ ổ đĩa. Dev xong một task thì gửi điều phối: mã commit, lệnh đã chạy, kết quả nguyên văn, điều chưa làm. Điều phối chuyển mã commit cho QA, dev làm task kế. QA trả về `đạt` hoặc danh sách lỗi: bước lặp lại, kết quả mong đợi, kết quả thật, mức độ. Một lỗi quay lại dev tối đa 3 vòng. Lỗi thuộc quy tắc an toàn chặn việc gộp; lỗi hiển thị thì không chặn task sau.

## Hợp đồng lõi

K2 chốt mục này sau khi thử. Sau đó chỉ điều phối được sửa, và phải báo cả hai dev.

`apps/core/crates/host-core/src/services/chat/mod.rs`, xuất lại qua `facade.rs`:

```rust
pub enum ChatPhase { Idle, Working, Asking, Unsure, Blocked }
pub enum ChatBlock { External, Ended, Offline }
pub struct ChatDoing { pub cat: String, pub target: Option<String> }
pub struct ChatChoice { pub index: u32, pub number: Option<u8>, pub label: String, pub checked: Option<bool>, pub other: bool, pub submit: bool }
pub struct ChatMenu {
    pub sig: String, pub seq: u64, pub kind: TermMenuKind, pub question: String,
    pub target: Option<String>, pub target_cut: bool,
    pub plan: Option<String>, pub plan_cut: bool,
    pub answerable: bool, pub items: Vec<ChatChoice>,
}
pub struct ChatState { pub phase: ChatPhase, pub block: Option<ChatBlock>, pub draft: bool, pub since: Option<String>, pub doing: Option<ChatDoing>, pub menu: Option<ChatMenu> }
pub enum ChatResult { Sent, TextOnly, Busy, Menu, Draft, Unsure, Changed, Gone, Empty, TooLong, Shell, Failed }
pub struct ChatSent { pub result: ChatResult, pub echo: Option<String> }
pub struct ChatAnswer { pub sig: String, pub seq: u64, pub index: u32, pub checked: Vec<u32>, pub text: Option<String> }

pub type ChatSink = Arc<dyn Fn(ChatState) + Send + Sync>;
pub fn chat_open(core: &Arc<HostCore>, session: &str, sink: ChatSink) -> Result<ChatLink, String>;
impl ChatLink {
    pub fn state(&self) -> ChatState;
    pub fn send(&self, text: &str) -> ChatSent;
    pub fn answer(&self, a: &ChatAnswer) -> ChatResult;
    pub fn stop(&self, since: &str) -> ChatResult;
}
```

- `ChatLink` mở khi Chat hiện, `Drop` khi ẩn. `send`, `answer`, `stop` chạy chặn: gọi ngoài luồng giao diện.
- `session` là id terminal của máy này. Session máy khác: giao diện tự khóa, không mở `ChatLink`.
- `index` là vị trí trong `items`, từ 0. `number` là số 1 đến 9 terminal đang hiện, dùng cho phím tắt; không có thì `None`.
- `seq` tăng mỗi khi một câu hỏi mới hiện ra. Nó phân biệt hai câu hỏi giống hệt nhau, `sig` thì không.
- `checked` là danh sách `index` đang được chọn mà giao diện nhìn thấy.
- `answerable = false`: chỉ hiện nút "Mở Terminal". Giao diện không tự suy luận điều này.
- `echo = None` khi gửi lệnh `/`: không vẽ bong bóng chờ.

Ba chỗ cụ thể hơn spec, cùng ý nghĩa: `Unsure` và `Shell` là hai lý do từ chối spec có mô tả nhưng chưa đặt mã; `seq` và `answerable` đưa hai luật "khóa thẻ" và "không đủ thông tin thì không cho bấm" vào lõi; `block = remote` do giao diện giữ.

Dòng JSON của `ccm:chat` thêm hai trường tùy chọn: `mid: true` ở tin `me`, `errs: n` ở nhóm `tools` (tổng lỗi, kể cả bước nằm ngoài 30 bước đầu).

### Chữ giao diện

Win: `apps/win/i18n/{vi,en}.json`. Mac: `Localizable.xcstrings`. Hai bên cùng khóa; khóa cũ cùng nghĩa thì dùng lại.

| Khóa | vi | en |
|---|---|---|
| `chat.sum.read` / `search` / `run` | Đã đọc {n} file / tìm {n} lần / chạy {n} lệnh | Read {n} files / searched {n} times / ran {n} commands |
| `chat.sum.edit` / `web` / `agent` / `other` | sửa {n} lần / tra web {n} lần / gọi {n} agent phụ / {n} việc khác | made {n} edits / {n} web lookups / started {n} subagents / {n} other steps |
| `chat.sum.errs`, `chat.sum.more` | {n} lỗi, và {n} bước nữa | {n} failed, and {n} more steps |
| `chat.live`, `chat.live.unknown` | Đang {việc} {đích}, {thời gian}; Đang làm việc | {doing} {target}, {time}; Working |
| `chat.latest`, `chat.stale` | Mới nhất; Mất kết nối, đây là dữ liệu cũ | Latest; Disconnected, showing older data |
| `chat.copy`, `chat.openTerminal`, `chat.viewChanges` | Chép; Mở Terminal; Xem thay đổi | Copy; Open Terminal; View changes |
| `chat.pending`, `chat.pending.missing` | Đã gửi, đang chờ agent nhận; Chưa thấy agent nhận. Mở Terminal để kiểm tra | Sent, waiting for the agent to pick it up; The agent has not picked this up. Open Terminal to check |
| `chat.no.menu`, `chat.no.draft` | Trả lời câu hỏi ở trên trước.; Terminal đang có chữ chưa gửi. | Answer the question above first.; There is unsent text in the terminal. |
| `chat.no.textOnly`, `chat.no.shell` | Chữ đang nằm trong Terminal, chưa gửi; Lệnh ! chỉ chạy trong Terminal | The text is in the terminal but was not sent; ! commands only run in Terminal |
| `chat.no.tooLong`, `chat.no.changed`, `chat.no.busy` | Tin dài quá 20.000 ký tự; Câu hỏi vừa thay đổi; Đang xử lý lệnh trước, thử lại sau | Message is over 20,000 characters; The question just changed; Still handling the previous action, try again |
| `chat.unsure`, `chat.unsure.body` | Terminal đang hiện thứ Chat chưa đọc được; Mở Terminal để xem và trả lời ở đó. Nội dung bạn đang gõ vẫn được giữ. | Chat cannot read what the terminal is showing; Open Terminal to see it and answer there. Your draft is kept. |
| `chat.stop`, `chat.stopping`, `chat.stopFailed` | Dừng; Đang dừng; Agent chưa dừng | Stop; Stopping; The agent has not stopped |
| `chat.ask.permission` / `question` / `plan` / `picker` | {agent} xin quyền / {agent} hỏi / {agent} trình kế hoạch / Chọn trong {agent} | {agent} asks for permission / {agent} asks / {agent} proposes a plan / Choose in {agent} |
| `chat.ask.cut`, `chat.ask.submit`, `chat.ask.other` | Lệnh đã rút gọn; Gửi câu trả lời; Câu trả lời khác | Command shortened; Submit answer; Other answer |
| `chat.ask.terminalOnly` | Chat chưa đọc đủ câu hỏi này. Trả lời trong Terminal. | Chat could not read this question in full. Answer it in Terminal. |

---

# Phần A. Điều phối

Không viết code sản phẩm. Đọc diff và kết quả test của từng task trước khi gộp.

### Task K1: Thử phản ứng thật của Claude Code và Codex

**Files:**
- Create: `docs/desktop-chat-trials.md`
- Create: `apps/core/crates/term-core/tests/fixtures/chat/*.json` (dạng `{ "lines": [...], "cursor": { "x", "y" } }`, đã thay mọi tên, đường dẫn, nội dung riêng)

**Interfaces:**
- Produces: màn hình mẫu cho C2 đến C6; bảng quyết định cho K2.

- [ ] **Step 1: Ghi phiên bản và dung lượng.** Chạy `claude --version`, `codex --version`, `df -h .`. Ghi vào đầu `docs/desktop-chat-trials.md`.
- [ ] **Step 2: Thu màn hình** bằng `scripts/capture-term-menu.mjs` trong một thư mục git tạm, session bỏ đi, ở 110 cột và 44 cột. Script cần `@lydell/node-pty` và `@xterm/headless`, hai gói không còn trong repo: cài vào một thư mục tạm ngoài repo, rồi chạy với `NODE_PATH=<thư mục tạm>/node_modules`. Không sửa `package.json`. Tên file: `<agent>-<tình huống>-<cột>.json`, các tình huống: `idle`, `working`, `working-draft`, `perm-short`, `perm-long` (lệnh hơn 40 dòng), `perm-edit`, `ask-one`, `ask-multi`, `ask-multi-submit`, `ask-other-typing`, `plan`, `model-picker`, `pasted-long`.
- [ ] **Step 3: Trả lời 7 câu hỏi**, mỗi câu ghi: thao tác, màn hình trước và sau, dòng tương ứng trong file session, kết luận.

| # | Câu hỏi | Nếu không như mong đợi |
|---|---|---|
| 1 | Gõ và Enter khi đang chạy: ô gõ đọc là trống? tin có xếp hàng? (cả hai agent) | Khóa gửi khi đang chạy cho riêng agent đó |
| 2 | Khối chữ trên câu xin quyền đọc được đủ không; đường biên trên là gì? | Loại đó `answerable = false` |
| 3 | Codex ghi tin nhận giữa lượt ở đâu? | Khóa gửi khi đang chạy cho Codex |
| 4 | Esc khi có tin xếp hàng: mất, còn, hay quay về ô gõ? | Quay về: báo "Tin đang nằm trong Terminal". Mất: bỏ bong bóng, trả chữ về ô Chat nếu ô trống |
| 5 | Dán nhiều dòng bằng `\n` trong khối dán (như `PaneInput::prompt` hiện nay; Telegram thì dùng `\r`): hai agent có giữ đúng số dòng không? Dán dài có thành nhãn "Pasted text" không? | Sai số dòng: C4 đổi sang `\r` và sửa test theo. Có nhãn: trước Enter chỉ kiểm ô gõ khác rỗng và không có câu hỏi |
| 6 | "Câu trả lời khác" và nút gửi nhiều lựa chọn nhận phím gì? | Mục đó mở Terminal |
| 7 | Nội dung `ExitPlanMode` có trong file session trước khi màn duyệt hiện không? | Thẻ plan `answerable = false` |

- [ ] **Step 4: Kiểm dữ liệu riêng.** Run: `grep -rnE "/Users/|@|sk-|hoicham" apps/core/crates/term-core/tests/fixtures/chat docs/desktop-chat-trials.md`. Expected: không có dòng nào.
- [ ] **Step 5: Commit** hai đường dẫn trên: `test(core): terminal screens for desktop chat`.

### Task K2: Ghi ngoại lệ, chốt hợp đồng, mở nhánh

**Files:**
- Modify: `docs/core-principle.md`, `CLAUDE.md` (danh sách ngoại lệ), `docs/claude-code-integration.md` (§11as), `docs/codex-integration.md`, file kế hoạch này

**Interfaces:**
- Consumes: bảng kết luận của K1.
- Produces: Hợp đồng lõi đã chốt; các nhánh ở bảng trên.

- [ ] **Step 1: Ghi ba ngoại lệ** theo bảng "Quy tắc an toàn cần sửa" của spec: số 6 mở rộng (thẻ trong Chat, chữ "câu trả lời khác" kèm Enter), số 19 làm rõ (gửi khi đang chạy, hai lần đọc ổn định, `/` được, `!` không), số 20 mới (nút dừng gửi một Esc). Mục 1 đến 18 giữ nguyên.
- [ ] **Step 2: Áp kết luận K1** vào Hợp đồng lõi và các task bị ảnh hưởng. Kết luận nào thu hẹp phạm vi chủ nhân đã duyệt thì báo chủ nhân trước khi mở nhánh.
- [ ] **Step 3: Commit** `docs: owner-approved chat exceptions 6, 19, 20`, rồi tạo nhánh và worktree bằng skill `superpowers:using-git-worktrees`.

### Task K3: Cổng gộp

- [ ] **Cổng 1, sau C1:** QW1 đạt phần C1. Gộp vào `feat/desktop-chat`, rồi vào `feat/desktop-chat-mac`. Dev Mac bắt đầu M1.
- [ ] **Cổng 2, sau C7:** QW1 đạt toàn bộ. Chạy trong `apps/core`: `cargo test --locked -j 4 --workspace`. Expected: không lỗi mới so với mốc QW1 đã ghi. Gộp vào cả hai nhánh dev. Dev Mac bắt đầu M3.
- [ ] **Cổng 3, sau W3 và M4:** QW2, QM2 đạt. Gộp cả hai; xung đột trong `ffi-swift` do Dev Mac giải, trong lõi do Dev Win giải.
- [ ] Trước mỗi lần cho build: `df -h .`. Còn dưới 5 GB thì dừng, báo chủ nhân, không tự xóa gì ngoài thư mục build do đội tạo.

### Task K4: Đóng việc

**Files:** Modify: `.code_index/{win-workspace,mac-orca-workspace,mac-plan-card,chat-plan-card,core-vm-p8,host-core-io,host-core-answer,term-core-menu,_meta}.md`

- [ ] **Step 1:** Cập nhật chỉ mục. Run: `node scripts/index-check.mjs`. Expected: 0 lỗi.
- [ ] **Step 2:** Run: `npm run qa -- --base=master`. Expected: đạt; lỗi có từ trước ghi riêng, kèm bằng chứng từ mốc.
- [ ] **Step 3:** Một reviewer mới đọc toàn nhánh theo `superpowers:requesting-code-review`, ưu tiên `services/chat`.
- [ ] **Step 4:** Báo chủ nhân: bảng nghiệm thu hai cột Mac và Windows, mỗi ô là `đạt`, `lỗi` hoặc `chưa thử`; danh sách mục phải mở Terminal do K1. Hỏi chủ nhân về việc gộp vào `master`.

---

# Phần B. Dev Win: lõi chung

Chỉ sửa `apps/core` trừ `ffi-swift`. Lệnh test chạy trong `apps/core`, có `--locked -j 4`.

### Task C1: Tin giữa lượt và tổng số lỗi

**Files:**
- Modify: `apps/core/crates/core-transcript/src/chat/{mod,claude,codex,item_json}.rs`
- Modify: `apps/core/crates/core-vm/src/chat/model.rs` (đang gần 300 dòng: tách phần parse sang `chat/parse.rs` nếu vượt)
- Test: `apps/core/crates/core-transcript/src/chat/tests_mid.rs`, `apps/core/crates/core-vm/tests/chat_mid.rs`

**Interfaces:**
- Produces: `Body::Me { raw: String, mid: bool }`, `Body::Tools { sum, items, more, errs: u64 }`; `ChatBody::Me { text, cut, mid: bool }`, `ChatBody::Tools { sum, items, more, errs: Option<u64> }`.

- [ ] **Step 1: Viết test thất bại**

```rust
fn queued(text: Value, kind: &str, mode: &str) -> String {
    line(json!({ "type": "attachment", "uuid": "q1", "timestamp": TS, "attachment": { "type": "queued_command", "prompt": text, "commandMode": mode, "origin": { "kind": kind } } }))
}

#[test]
fn a_message_taken_mid_turn_is_shown_and_keeps_the_turn() {
    let body = prompt("u1", "start") + &tool("m1", "t1", "Edit", json!({ "file_path": "C:\\work\\api\\a.rs", "old_string": "a", "new_string": "b" })) + &queued(json!("thêm test\ncho 16:9 sk-SECRET"), "human", "prompt") + &say("m2", "ok", Some("end_turn"));
    let pg = page(&file("mid", &body), Agent::Claude, ROOT, None, 100, &Fake, false).unwrap();
    let me: Vec<&Value> = pg.items.iter().filter(|i| i["k"] == "me").collect();
    assert_eq!(me.len(), 2);
    assert_eq!((me[1]["mid"].clone(), me[1]["text"].clone()), (json!(true), json!("thêm test\ncho 16:9 ••••")));
    assert!(me[0].get("mid").is_none());
    assert_eq!(pg.items.iter().filter(|i| i["k"] == "files").count(), 1);
}

#[test]
fn only_a_human_prompt_counts() {
    for (kind, mode) in [("agent", "prompt"), ("human", "bash")] {
        let pg = page(&file("mid-no", &(prompt("u1", "start") + &queued(json!("x"), kind, mode))), Agent::Claude, ROOT, None, 100, &Fake, false).unwrap();
        assert_eq!(pg.items.len(), 1, "{kind} {mode}");
    }
}

#[test]
fn failures_past_the_first_thirty_steps_are_counted() {
    let mut body = prompt("u1", "go");
    for i in 0..45 {
        body += &tool(&format!("m{i}"), &format!("t{i}"), "Bash", json!({ "command": "x" }));
        body += &result(&format!("t{i}"), i == 3 || i == 44);
    }
    let pg = page(&file("errs", &body), Agent::Claude, ROOT, None, 100, &Fake, false).unwrap();
    assert_eq!((pg.items[1]["errs"].clone(), pg.items[1]["more"].clone()), (json!(2), json!(15)));
}
```

Thêm test cho `prompt` dạng danh sách (chữ + ảnh cho ra `"[ảnh]"`), và cho dòng Codex tìm được ở K1 câu 3. `chat_mid.rs`: `parse_chat_item` đọc `mid`, `errs`; thiếu trường thì `false`, `None` và JSON serialize không có trường đó.

- [ ] **Step 2:** Run: `cargo test --locked -j 4 -p core-transcript chat::tests_mid`. Expected: FAIL.
- [ ] **Step 3: Viết code.** `claude::wants` cho qua dòng `attachment` chỉ khi có `"queued_command"`; các dòng attachment khác vẫn bị bỏ trước khi parse JSON. Chữ đi qua `prompt_text`. Tin `mid` không gọi phần mở lượt mới, không tách nhóm file hay plan. Trong `core-vm::chat_view`, tin `mid` không gọi `flush`.
- [ ] **Step 4:** Run: `cargo test --locked -j 4 -p core-transcript -p core-vm`. Expected: PASS, golden cũ không đổi.
- [ ] **Step 5: Commit** `feat(core): chat keeps messages taken mid-turn and counts failed steps`

### Task C2: Đọc khối câu hỏi trên màn hình

**Files:**
- Create: `apps/core/crates/term-core/src/menu/block.rs`
- Modify: `apps/core/crates/term-core/src/menu/{mod,state}.rs`
- Test: `apps/core/crates/term-core/tests/menu_block.rs`

**Interfaces:**
- Consumes: `Screen`, `TermMenu`, `find_composer`, fixture K1.
- Produces:

```rust
pub struct MenuBlock { pub text: String, pub clipped: bool }
pub fn menu_block(lines: &[String], menu: &TermMenu) -> MenuBlock;
pub struct SeenMenu { pub menu: TermMenu, pub question: String, pub block: MenuBlock }
pub struct ChatScreen { pub ask: ScreenAsk, pub composer: Option<Range<usize>>, pub empty: bool, pub seen: Option<SeenMenu> }
pub fn read_chat_screen(screen: &Screen) -> ChatScreen;
```

- [ ] **Step 1: Viết test thất bại.** Hàm `load(name: &str) -> Screen` đọc fixture K1.

```rust
#[test]
fn the_block_holds_the_command_and_not_the_options() {
    let seen = read_chat_screen(&load("claude-perm-short-110")).seen.unwrap();
    assert!(seen.block.text.contains("git status"));
    assert!(!seen.block.text.contains("1. Yes"));
    assert!(!seen.block.clipped);
}

#[test]
fn a_block_that_starts_above_the_screen_is_marked() {
    assert!(read_chat_screen(&load("claude-perm-long-110")).seen.unwrap().block.clipped);
}

#[test]
fn two_commands_with_the_same_options_give_two_blocks() {
    let a = load("claude-perm-short-110");
    let mut b = a.clone();
    for l in b.lines.iter_mut().chain(b.solid.iter_mut()) { *l = l.replace("git status", "git push"); }
    let (a, b) = (read_chat_screen(&a).seen.unwrap(), read_chat_screen(&b).seen.unwrap());
    assert_eq!(a.menu, b.menu);
    assert_ne!(a.block, b.block);
}

#[test]
fn a_narrow_pane_keeps_each_label_with_its_number_or_is_not_a_menu() {
    let wide = read_chat_screen(&load("claude-perm-short-110")).seen.unwrap();
    if let Some(narrow) = read_chat_screen(&load("claude-perm-short-44")).seen {
        assert_eq!(narrow.menu.items.len(), wide.menu.items.len());
        for (n, w) in narrow.menu.items.iter().zip(&wide.menu.items) {
            assert_eq!(n.index, w.index);
            assert!(w.label.starts_with(n.label.as_str()));
        }
    }
}

#[test]
fn a_working_screen_shows_an_empty_box() {
    let s = read_chat_screen(&load("claude-working-110"));
    assert!(s.ask == ScreenAsk::Clear && s.empty && s.composer.is_some());
    let d = read_chat_screen(&load("claude-working-draft-110"));
    assert!(d.ask == ScreenAsk::Draft && !d.empty);
}
```

Lặp test đầu cho `codex-perm-short-110`. Lệnh `git status` là lệnh K1 dùng khi thu fixture `perm-short`.

- [ ] **Step 2:** Run: `cargo test --locked -j 4 -p term-core --test menu_block`. Expected: FAIL.
- [ ] **Step 3: Viết code.** Khối đi từ dòng ngay trên lựa chọn đầu lên tới đường biên K1 câu 2 đã ghi cho từng agent, bỏ khung bằng `unframe`. Chạm dòng 0 mà chưa gặp biên thì `clipped = true`. `scan_screen` gọi `menu_block`; `ScreenAsk` không đổi giá trị cho màn hình nào.
- [ ] **Step 4:** Run: `cargo test --locked -j 4 -p term-core`. Expected: PASS, gồm `golden_menu` và `menu_state`.
- [ ] **Step 5: Commit** `feat(core): read the text block above a terminal menu`

### Task C3: `ChatState` và `ChatLink`

**Files:**
- Create: `apps/core/crates/host-core/src/services/chat/{mod,state,world,link}.rs`, `apps/core/crates/core-transcript/src/chat/plan_ask.rs`
- Modify: `apps/core/crates/host-core/src/term_hub/{board,track}.rs`, `term_hub.rs`, `services/mod.rs`, `facade.rs`, `ipc/chat.rs` (`WATCH_MAX` 4 thành 8)
- Test: `apps/core/crates/host-core/src/services/chat/{state_tests,link_tests}.rs`

**Interfaces:**
- Consumes: `read_chat_screen`; `VmHandle::{pane_of, turn_of, add_tap, snapshot}`; `TermHub::open(&TermOpen::Attach { id, view: true }, ..)`; `ShellClean`.
- Produces: kiểu và `chat_open` trong Hợp đồng, cùng:

```rust
pub struct ChatSession { pub status: TerminalStatus, pub since: Option<String>, pub pane: Option<String>, pub ended: bool, pub doing: Option<ChatDoing> }
pub trait ChatWorld: Send + Sync {
    fn online(&self) -> bool;
    fn session(&self, id: &str) -> Option<ChatSession>;
    fn screen(&self, pane: &str) -> Option<ChatScreen>;
    fn plan(&self, id: &str) -> Option<String>;
    fn keys(&self, pane: &str, bytes: &[u8], guard: KeysGuard<'_>) -> Result<(), KeysError>;
    fn now_ms(&self) -> u64;
    fn pause(&self, d: Duration);
}
pub struct ChatMemo { pub unread_since: Option<u64>, pub seq: u64, pub last_sig: Option<String>, pub last_phase: ChatPhase }
pub fn derive(w: &dyn ChatWorld, session: &str, memo: &mut ChatMemo) -> ChatState;
pub fn chat_sig(seen: &SeenMenu) -> String;
pub fn pending_plan(path: &Path) -> io::Result<Option<String>>;
pub fn chat_screen(&self, owner: &str) -> Option<ChatScreen>;
pub fn add_tap(&self, f: BoardListener) -> BoardTap;
```

`pending_plan` ở `core-transcript`, `chat_screen` trên `TermHub`, `add_tap` trên `TermBoard`. `KeysError` và `KeysGuard` lấy từ `term_hub`. `FakeWorld` đặt ở `services/chat/fake.rs` (`#[cfg(test)]`), giữ hàng đợi màn hình theo thời điểm, đồng hồ chỉ chạy khi gọi `pause`, và ghi mọi phím; C4 đến C6 dùng lại.

- [ ] **Step 1: Viết test thất bại cho `derive`**

| Test | Đầu vào | Kết quả phải đúng |
|---|---|---|
| `menu_beats_status` | Codex `working`, màn hình có menu | `Asking`, `menu.is_some()` |
| `unread_shows_only_after_two_seconds` | `working`, màn `Unsure` lúc 0, 1.999, 2.000 ms | `Working`, `Working`, `Unsure` |
| `draft_is_a_flag` | `idle`, màn `Draft` | `Idle`, `draft` |
| `blocks` | không pane; đã kết thúc; monitor tắt | `External`; `Ended`; `Offline` |
| `waiting_without_a_menu_is_idle` | `waiting`, màn `Clear` | `Idle` |
| `sig_covers_the_block_and_not_the_ticks` | hai lệnh khác nhau; cùng menu khác ô chọn | `sig` khác; `sig` giống |
| `seq_grows_for_an_identical_next_prompt` | menu, `Clear`, cùng menu đó | `sig` giống, `seq` tăng 1 |
| `a_permission_without_a_full_block_is_not_answerable` | khối rỗng; khối `clipped` | `answerable == false`, `target == None` |
| `a_long_command_is_cut_but_answerable` | khối 2.500 ký tự, không `clipped` | 2.000 ký tự, `target_cut`, `answerable` |
| `a_secret_split_over_two_rows_is_not_answerable` | token dài bị ngắt giữa hai dòng | `answerable == false`, `target == None` |
| `a_plan_needs_its_text` | menu `Plan`, `plan()` là `None`; là 9.000 ký tự | `answerable == false`; 8.000 ký tự, `plan_cut` |

Luật cho secret bị ngắt: che khối gốc và che khối đã nối các dòng; bản nối có nhiều chỗ bị che hơn thì coi như không đọc được. `label` và `question` cũng qua `ShellClean`.

- [ ] **Step 2: Viết test cho `ChatLink`**: mở hai link cùng session, đổi màn hình một lần thì mỗi `sink` nhận đúng một `ChatState` mới; trạng thái không đổi thì không gọi; pane chưa có kết nối thì đúng một view được gắn, `Drop` thì bỏ; pane đã có kết nối thì không gắn thêm; sau `Drop` không còn lời gọi nào; `pending_plan` trả plan của `ExitPlanMode` cuối chưa có `tool_result`, có rồi thì `None`.
- [ ] **Step 3:** Run: `cargo test --locked -j 4 -p host-core services::chat`. Expected: FAIL.
- [ ] **Step 4: Viết code.** Mỗi `ChatLink` có một luồng chờ tín hiệu từ tap của board và một tap VM dùng chung; `recv_timeout` chỉ dùng cho mốc 2 giây. `chat_screen` đọc thẳng `Track`, không qua luật im 100 ms. `doing` lấy từ `current_tool` và `current_tool_summary` của agent chính. Listener cũ của `VmHandle` trên board giữ nguyên.
- [ ] **Step 5:** Run lại Step 3 và `cargo test --locked -j 4 -p host-core`. Expected: PASS.
- [ ] **Step 6: Commit** `feat(core): live chat state for a visible pane`

### Task C4: Gửi

**Files:**
- Create: `apps/core/crates/host-core/src/services/chat/{steady,send}.rs`
- Test: `apps/core/crates/host-core/src/services/chat/send_tests.rs`

**Interfaces:**
- Consumes: `ChatWorld`, `FakeWorld`; `TextGate::{begin, end}` đang có, để toast và Chat không gõ chồng nhau; `SUBMIT_DELAY`.
- Produces:

```rust
pub const CHAT_TEXT_MAX: usize = 20_000;
pub fn steady<T: PartialEq>(w: &dyn ChatWorld, read: &dyn Fn() -> T) -> Option<T>;
pub fn clean_prompt(raw: &str) -> Result<String, ChatResult>;
pub fn echo_of(text: &str) -> Option<String>;
pub fn send(w: &dyn ChatWorld, gate: &Mutex<TextGate>, session: &str, raw: &str) -> ChatSent;
pub fn paste(w: &dyn ChatWorld, pane: &str, text: &str, ready: KeysGuard<'_>) -> Result<(), ChatResult>;
```

- [ ] **Step 1: Viết test thất bại**

```rust
#[test]
fn three_vietnamese_lines_go_in_one_paste_then_one_enter() {
    let w = FakeWorld::idle();
    let out = send(&w, &Default::default(), "s", "một\nhai\u{7}\r\nba");
    assert_eq!(out, ChatSent { result: ChatResult::Sent, echo: Some("một\nhai\nba".into()) });
    assert_eq!(w.typed(), ["\u{1b}[200~một\nhai\nba\u{1b}[201~", "\r"]);
}

#[test]
fn a_menu_during_a_long_paste_closes_the_paste_and_holds_enter() {
    let w = FakeWorld::idle().menu_after_keys(1);
    let out = send(&w, &Default::default(), "s", &"ế".repeat(20_000));
    assert_eq!(out.result, ChatResult::TextOnly);
    assert!(w.typed().last().unwrap().ends_with("\u{1b}[201~"));
    assert!(!w.typed().iter().any(|k| k == "\r"));
}
```

| Test | Phải đúng |
|---|---|
| `refusals_type_nothing` | menu, nháp, không đọc được, đã kết thúc, chỉ có khoảng trắng, 20.001 ký tự, `!ls` cho `Menu`, `Draft`, `Unsure`, `Gone`, `Empty`, `TooLong`, `Shell`; `typed()` rỗng |
| `a_busy_terminal_still_takes_a_message` | vùng trên ô gõ đổi mỗi lần đọc, ô gõ trống và đứng yên: `Sent` |
| `a_moving_box_is_refused_after_one_second` | ô gõ đổi chỗ mỗi lần đọc: `Unsure`, đồng hồ dừng ở 1.000 đến 1.050 ms |
| `chunks_fit_the_channel` | mọi khúc tối đa 8.001 byte, ghép lại đúng nguyên văn, không cắt giữa ký tự |
| `an_empty_box_after_the_paste_holds_enter` | ô vẫn trống sau khi dán: `TextOnly` |
| `slash_has_no_echo` | `/model`: `Sent`, `echo == None` |
| `echo_matches_the_transcript` | cùng một chữ (secret, thẻ `<system-reminder>`, 5.000 ký tự) qua `echo_of` và qua `Builder` + `to_json` cho `text` giống nhau |
| `one_action_per_pane` | gate đang giữ pane: `Busy` |

- [ ] **Step 2:** Run: `cargo test --locked -j 4 -p host-core chat::send`. Expected: FAIL.
- [ ] **Step 3: Viết code.** `steady` đọc mỗi 50 ms, nhận khi giá trị giữ nguyên ít nhất 100 ms, bỏ sau 1 giây. Giá trị so cho việc gửi: `(ask, composer, empty)`. Bộ lọc trước mỗi lần ghi đọc lại màn hình. Khúc sau khúc đầu chỉ cần không có câu hỏi. `clean_prompt` đổi `\r\n` và `\r` thành `\n`, giữ `\n` và `\t`, bỏ ký tự điều khiển khác. Áp kết luận K1 câu 1, 3, 5.
- [ ] **Step 4:** Run lại Step 2. Expected: PASS.
- [ ] **Step 5: Commit** `feat(core): send from chat while the agent works`

### Task C5: Trả lời

**Files:**
- Create: `apps/core/crates/host-core/src/services/chat/answer.rs`
- Test: `apps/core/crates/host-core/src/services/chat/answer_tests.rs`

**Interfaces:**
- Consumes: `steady`, `paste`, `clean_prompt`, `chat_sig`, `ChatMemo`, `plan_menu_keys`, `plan_highlight_keys`.
- Produces: `pub fn answer(w: &dyn ChatWorld, gate: &Mutex<TextGate>, memo: &Mutex<ChatMemo>, session: &str, a: &ChatAnswer) -> ChatResult`

- [ ] **Step 1: Viết test thất bại**

| Test | Phải đúng |
|---|---|
| `a_numbered_choice_types_its_number` | `index` 1 của menu xin quyền: `Sent`, `typed() == ["2"]` |
| `another_command_with_the_same_options_types_nothing` | khối đổi `git status` thành `git push` trước khi bấm: `Changed`, không phím |
| `a_change_between_the_read_and_the_key_types_nothing` | màn hình đổi ngay trong guard: `Changed`, không phím |
| `a_double_click_does_not_answer_the_identical_next_prompt` | trả lời `seq` 1, câu giống hệt hiện ra (`seq` 2), gửi lại `seq` 1: `Changed`, tổng một phím |
| `an_answered_prompt_stays_locked` | trả lời hai lần khi màn hình chưa đổi: lần hai `Busy` |
| `not_answerable_types_nothing` | `answerable == false`: `Unsure`, không phím |
| `a_tick_needs_the_ticks_the_owner_saw` | `checked` khác màn hình: `Changed`; khớp: một phím |
| `submit_moves_reads_and_presses_enter` | phím di chuyển, đọc thấy dòng Submit đang chọn, rồi `\r` |
| `submit_on_another_row_holds_enter` | sau khi di chuyển dòng chọn khác: `Changed`, không `\r` |
| `other_types_into_the_same_question` | di chuyển, đọc lại, dán, `\r`; câu hỏi đổi sau khi dán: `TextOnly` |
| `other_needs_text` | mục `other` mà `text` rỗng: `Empty` |

- [ ] **Step 2:** Run: `cargo test --locked -j 4 -p host-core chat::answer`. Expected: FAIL.
- [ ] **Step 3: Viết code.** Giá trị so của `steady` là `(sig, ô chọn, dòng đang chọn)`. Khóa sau khi trả lời hết khi `seq` đổi, hoặc sau 2 giây nếu terminal không phản ứng, để thẻ không kẹt vĩnh viễn; đổi ô chọn không khóa. Phím Submit và Other theo K1 câu 6. `TermHub::answer_menu` và `answer_keys` giữ nguyên cho toast, Inbox, điện thoại.
- [ ] **Step 4:** Run lại Step 2, rồi `cargo test --locked -j 4 -p host-core`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(core): answer agent questions from chat`

### Task C6: Dừng

**Files:** Create: `apps/core/crates/host-core/src/services/chat/stop.rs`; Test: `stop_tests.rs` cùng thư mục

**Interfaces:**
- Produces: `pub fn stop(w: &dyn ChatWorld, gate: &Mutex<TextGate>, session: &str, since: &str) -> ChatResult`

- [ ] **Step 1: Viết test thất bại:** đang chạy đúng lượt cho `Sent` và `typed() == ["\u{1b}"]`; `since` cũ, hoặc đã `idle`, cho `Changed`; có menu cho `Menu`; màn không đọc được cho `Unsure`; menu hiện ra giữa lúc kiểm và lúc gõ cho `Menu`. Bốn trường hợp sau: không phím nào.
- [ ] **Step 2:** Run: `cargo test --locked -j 4 -p host-core chat::stop`. Expected: FAIL.
- [ ] **Step 3: Viết code.** Một lần đọc mới nhất, đọc lại trong guard. Trạng thái và `since` cũng kiểm lại trong guard.
- [ ] **Step 4:** Run lại Step 2. Expected: PASS.
- [ ] **Step 5: Commit** `feat(core): stop a running turn from chat`

### Task C7: Tin đang chờ

**Files:**
- Create: `apps/core/crates/core-vm/src/chat/pending.rs`
- Test: `apps/core/crates/core-vm/tests/chat_pending.rs`

**Interfaces:**
- Produces:

```rust
pub struct PendingMsg { pub id: u64, pub text: String, pub missing: bool }
impl ChatPending {
    pub fn add(&mut self, echo: &str, now_ms: i64, log: &ChatLog) -> u64;
    pub fn sync(&mut self, log: &ChatLog, idle_since_ms: Option<i64>, now_ms: i64) -> bool;
    pub fn next_check_ms(&self, idle_since_ms: Option<i64>) -> Option<i64>;
    pub fn list(&self) -> &[PendingMsg];
}
```

- [ ] **Step 1: Viết test thất bại:** hai tin giống hệt, log có một tin mới thì còn một bong bóng, có hai thì hết; tin cũ cùng chữ có trước lúc gửi, kể cả khi tải thêm trang cũ, không được khớp; rảnh 9.999 ms thì `missing == false`, 10.000 ms thì `true`; đang chạy thì không bao giờ `missing`; đã `missing` mà tin tới muộn thì vẫn được thay; đổi `gen` mà tin có trong log mới thì vẫn khớp; `sync` trả `false` khi không có gì đổi.
- [ ] **Step 2:** Run: `cargo test --locked -j 4 -p core-vm --test chat_pending`. Expected: FAIL.
- [ ] **Step 3: Viết code.** Khớp khi chữ trùng `echo`, id chưa có lúc gửi và chưa dùng cho tin khác, `at` không sớm hơn lúc gửi quá 1 giây. Mốc 10 giây tính từ lúc muộn hơn giữa lúc gửi và lúc rảnh.
- [ ] **Step 4:** Run lại Step 2. Expected: PASS.
- [ ] **Step 5: Commit** `feat(core): track chat messages until the agent takes them`

---

# Phần C. Dev Win: giao diện Windows

Chỉ sửa `apps/win`. Test mới khai báo trong `apps/win/tests/suite/main.rs`. Lệnh chạy trong `apps/win`. `chat_pane.rs` (274 dòng) và `chat.rs` (309 dòng) gần trần 400, nên phần mới nằm ở file mới.

### Task W1: Hiện hội thoại

**Files:**
- Create: `apps/win/src/features/workspace/{chat_rows,chat_steps,chat_cards}.rs`
- Modify: `apps/win/src/features/workspace/{chat,chat_pane,mod}.rs`, `apps/win/i18n/{vi,en}.json`
- Test: `apps/win/tests/chat_view.rs`

**Interfaces:**
- Consumes: `ChatBody::{Me.mid, Tools.errs, Plan, Files}`, `tool_parts`, `top_action`, `anchor_top`, `near_bottom`, `ChatState::doing`.
- Produces: `pub fn steps_label(cx: &App, sum: &BTreeMap<String, u64>, errs: u64) -> SharedString`; `ChatPane::toggle_steps(&mut self, id: &str, cx: &mut Context<Self>)`; debug selector `chat-steps-<id>`, `chat-latest`, `chat-live`, `chat-plan`, `chat-files`, `chat-copy-<id>`.

- [ ] **Step 1: Viết test thất bại**

| Test | Phải đúng |
|---|---|
| `steps_read_as_one_sentence` | `{read: 8, search: 3, run: 2}`, 1 lỗi: `"Đã đọc 8 file, tìm 3 lần, chạy 2 lệnh"` và nhãn `"1 lỗi"` kèm icon |
| `an_open_group_stays_open_when_a_step_arrives` | mở nhóm, nhận bản mới cùng id: vẫn mở |
| `fifty_seven_steps_show_thirty_and_the_rest` | 30 dòng và `"và 27 bước nữa"` |
| `reading_above_does_not_jump` | cuộn lên, thêm tin: vị trí không đổi, có `chat-latest`; bấm thì tới cuối |
| `reaching_the_top_loads_thirty_older` | một yêu cầu `page` có `before`, `limit == 30`; mục đang đọc giữ vị trí |
| `the_session_name_is_not_a_message` | log rỗng: không có `chat-user`, có trạng thái trống |
| `a_hidden_chat_gives_its_watch_back` | ẩn Chat: một `unwatch` đúng `key`; hiện lại: `page` |
| `nothing_scrolls_sideways` | cửa sổ hẹp, đường dẫn và khối code dài: bề rộng nội dung không vượt cột |

- [ ] **Step 2:** Run: `cargo test --locked -j 4 --test suite chat_view`. Expected: FAIL.
- [ ] **Step 3: Viết code** theo wireframe của spec. Thẻ plan và file theo bố cục `PlanCardView`, `ChangedFilesView` của Mac; "Xem thay đổi" mở khung Changes bằng đường đang có. Nút chép cả câu trả lời hiện khi rê chuột hoặc focus. Mất kết nối: giữ hội thoại, hiện `chat.stale`.
- [ ] **Step 4:** Run lại Step 2 và `cargo test --locked -j 4 --test suite arch`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(win): chat shows steps, plan, files and live work`

### Task W2: Gửi, dừng, tin chờ

**Files:**
- Create: `apps/win/src/features/workspace/{chat_link,chat_composer}.rs`, `apps/win/src/vm/chat_port.rs`
- Modify: `apps/win/src/features/workspace/{chat,chat_pane}.rs`, `apps/win/src/term/hub.rs` hoặc file host mới cạnh nó, `apps/win/src/{vm,term}/pane_input.rs`, `apps/win/tests/chat_send.rs`
- Test: `apps/win/tests/chat_work.rs`

**Interfaces:**
- Consumes: `chat_open`, `ChatLink`, `ChatPending`.
- Produces:

```rust
pub trait ChatPort: Send + Sync { fn open(&self, session: &str, sink: ChatSink) -> Option<Arc<dyn ChatWork>>; }
pub trait ChatWork: Send + Sync {
    fn state(&self) -> ChatState;
    fn send(&self, text: &str) -> ChatSent;
    fn answer(&self, a: &ChatAnswer) -> ChatResult;
    fn stop(&self, since: &str) -> ChatResult;
}
pub fn note_key(out: ChatResult) -> Option<&'static str>;
```

Test dùng `DevChatPort`, ghi lại lời gọi và cho đặt `ChatState`.

- [ ] **Step 1: Viết test thất bại**

| Test | Phải đúng |
|---|---|
| `only_sent_clears_the_draft` | `Sent` xóa nháp; mọi kết quả khác giữ nháp và có `note_key` |
| `a_late_result_belongs_to_the_old_session` | đang gửi ở A thì chuyển sang B có nháp: B không đổi; A được xóa nháp |
| `a_message_sent_while_working_waits_with_a_dashed_bubble` | `echo` thành bong bóng `chat.pending`; tin thật tới thì còn một tin |
| `a_missing_message_says_so_and_is_not_resent` | rảnh 10 giây: `chat.pending.missing`, số lần `send` vẫn là 1 |
| `the_draft_stays_typable_while_asking` | `Asking`: gõ được, Enter không gửi, có `chat.no.menu` |
| `stop_locks_until_the_phase_changes` | bấm dừng: `chat.stopping`, bấm nữa không gọi; đổi phase thì mở; 5 giây thì `chat.stopFailed` |
| `escape_never_stops` | Esc trong ô nhập và trong hội thoại: `stop` không được gọi |
| `composing_enter_does_not_send` | đang ghép chữ `ế` mà Enter: không gửi |
| `a_hidden_chat_drops_its_link` | ẩn, đóng tab, đổi tab: số link mở về 0 |

- [ ] **Step 2:** Run: `cargo test --locked -j 4 --test suite chat_work`. Expected: FAIL.
- [ ] **Step 3: Viết code.** Gọi `ChatWork` trong `background_spawn`. Mốc 10 giây và 5 giây dùng `Timer` một lần theo `next_check_ms`. Bỏ `PaneInput::prompt`, `prompt_gate` và phần chỉ phục vụ chúng; `answer_*`, `menu` của Inbox giữ nguyên. Sửa `chat_send.rs` sang `DevChatPort`.
- [ ] **Step 4:** Run lại Step 2 và `cargo test --locked -j 4`. Expected: không lỗi mới so với mốc của QW1.
- [ ] **Step 5: Commit** `feat(win): send, queue and stop from chat`

### Task W3: Thẻ câu hỏi

**Files:** Create: `apps/win/src/features/workspace/{chat_ask,chat_ask_view}.rs`; Test: `apps/win/tests/chat_ask.rs`

**Interfaces:**
- Consumes: `ChatMenu`, `ChatWork::answer`.
- Produces: selector `chat-ask`, `chat-ask-<index>`, `chat-ask-submit`, `chat-ask-other`, `chat-ask-terminal`.

- [ ] **Step 1: Viết test thất bại**

| Test | Phải đúng |
|---|---|
| `every_kind_draws_its_card` | permission, codex-approval, ask, ask-multi, plan, picker: đúng tiêu đề, đủ lựa chọn nguyên văn, đúng thứ tự |
| `a_click_sends_what_the_card_shows` | `ChatAnswer` mang đúng `sig`, `seq`, `index`, `checked` của thẻ đang hiện |
| `typing_one_in_the_box_does_not_allow` | focus ở ô nhập, thẻ hiện ra, gõ `1`: chữ vào ô, `answer` không được gọi, focus không đổi |
| `number_keys_work_inside_the_card` | focus trong thẻ, phím `2`: mục có `number == 2` |
| `a_card_locks_after_a_click` | bấm hai lần liền: một lời gọi; `seq` mới thì mở khóa |
| `ticks_come_from_the_terminal` | bấm ô chọn: thẻ chỉ đổi khi `ChatState` mới tới |
| `an_unreadable_question_only_opens_the_terminal` | `answerable == false`: không nút lựa chọn, có `chat-ask-terminal` |
| `changed_says_so` | kết quả `Changed`: hiện `chat.no.changed` |

- [ ] **Step 2:** Run: `cargo test --locked -j 4 --test suite chat_ask`. Expected: FAIL.
- [ ] **Step 3: Viết code.** Thẻ thay `waiting_card` cho session của máy này; session máy khác giữ thẻ cũ. Phase `Unsure` hiện thẻ `chat.unsure`. Tab đi theo thứ tự tiêu đề, lựa chọn, ô khác, nút gửi, nút Terminal.
- [ ] **Step 4:** Run lại Step 2, `cargo test --locked -j 4`, và trong gốc repo: `node scripts/lint-ui-strings.mjs`, `node scripts/lint-test-ids.mjs`, `node scripts/native-arch-check.mjs`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(win): answer agent questions in chat`

---

# Phần D. Dev Mac

Chỉ sửa `apps/mac` và `apps/core/crates/ffi-swift`. Lệnh Swift chạy trong `apps/mac`. Cần sửa lõi thì báo điều phối.

### Task M0: Mốc ban đầu

- [ ] **Step 1:** Run ở gốc repo: `xcodebuild -version && xcodegen --version && node scripts/mac-core.mjs`. Expected: có hai phiên bản và `apps/mac/Frameworks/OrreryCore.xcframework`.
- [ ] **Step 2:** Run: `swift test`. Ghi số test đạt và tên từng test lỗi vào báo cáo cho điều phối. Đây là mốc để phân biệt lỗi mới với lỗi cũ.

### Task M1: Đưa hội thoại sang Swift

**Files:**
- Create: `apps/core/crates/ffi-swift/src/chat_log.rs`, `apps/mac/Sources/OrreryBridge/ChatFeed.swift`
- Modify: `apps/core/crates/ffi-swift/src/lib.rs`
- Test: `apps/core/crates/ffi-swift/tests/chat_log.rs`, `apps/mac/Tests/OrreryBridgeTests/ChatFeedTests.swift`

**Interfaces:**
- Consumes: C1; `apply_page`, `apply_items`, `chat_view`, `tool_parts`.
- Produces:

```rust
pub enum ChatBodyDto {
    Me { text: String, cut: bool, mid: bool },
    Ai { text: String, cut: bool },
    Tools { parts: Vec<ChatPartDto>, steps: Vec<ChatStepDto>, more: u32, errs: u32 },
    Files { root: String, files: Vec<ChatFileDto>, more: u32 },
    Plan { json: String },
    Sys { kind: String, text: Option<String> },
}
pub struct ChatRowDto { pub id: String, pub seq: u64, pub rev: u64, pub at: Option<i64>, pub body: ChatBodyDto }
pub enum ChatTakeDto { Same, Changed, Reload }
#[uniffi::constructor] pub fn new() -> Arc<ChatLogFfi>;
pub fn take_page(&self, json: String, older: bool) -> ChatTakeDto;
pub fn take_poll(&self, json: String) -> ChatTakeDto;
pub fn rows(&self) -> Vec<ChatRowDto>;
pub fn gen(&self) -> Option<String>;
pub fn older(&self) -> Option<u64>;
```

```swift
@MainActor @Observable public final class ChatFeed {
    public init(hub: ChannelHub, ref: SessionRef, ask: @escaping @MainActor () -> ChatAsk?)
    public private(set) var rows: [ChatRowDto]
    public private(set) var stale: Bool
    public func show()
    public func hide()
    public func loadOlder() async
}
public struct ChatAsk: Sendable, Equatable { public var agent: String; public var session: String; public var cwd: String }
```

`ChannelHub` là lớp `PlanFeed` đang dùng (`OrreryBridge/Channels.swift`); test đưa `FakeChannels` vào nó.

- [ ] **Step 1: Viết test Rust thất bại:** một trang rồi một lần poll cho cùng thứ tự với `chat_view`; `rev` thấp hơn bị bỏ; `gen` lạ trả `Reload`; JSON hỏng trả `Same` và không đổi dữ liệu.
- [ ] **Step 2: Viết test Swift thất bại:** `show()` gọi `page` rồi poll mỗi 1,5 giây; `hide()` ngừng poll và gọi `unwatch` đúng một lần; `loadOlder()` gửi `before`, `limit == 30`; id session đổi (`/clear`) thì bỏ hàng cũ, gọi `page` mới; lỗi kênh giữ `rows`, `stale == true`.
- [ ] **Step 3:** Run: `cargo test --locked -j 4 -p ffi-swift --test chat_log` trong `apps/core`; `swift test --filter ChatFeedTests`. Expected: FAIL.
- [ ] **Step 4: Viết code.** Không ghép hội thoại bằng Swift. Sau khi sửa `ffi-swift`: `node scripts/mac-core.mjs`.
- [ ] **Step 5:** Run lại Step 3 và `cargo test --locked -j 4 -p ffi-swift`. Expected: PASS, gồm `no_secret`.
- [ ] **Step 6: Commit** `feat(mac): chat log from the shared core`

### Task M2: Hiện hội thoại thật

**Files:**
- Create: `apps/mac/Sources/FeatureWorkspace/Views/{ChatRows,ChatSteps,ChatLive}.swift`, `Model/ChatRowsModel.swift`, `apps/mac/Sources/Router/AppModel+ChatFeed.swift`
- Modify: `Views/ChatView.swift`, `Model/ChatTimeline*.swift`, `apps/mac/Sources/Router/{AppModel+PlanFeed,RootView}.swift`, `Localizable.xcstrings`
- Test: `apps/mac/Tests/FeatureWorkspaceTests/ChatRowsTests.swift`, `apps/mac/Tests/AppShellTests/ChatPlanWiringTests.swift`

**Interfaces:**
- Consumes: `ChatFeed`, `KitMarkdown`, `PlanCardView`, `ChangedFilesView`.
- Produces: `enum ChatSource { case log([ChatRowDto]), activity([ChatItem]) }`; `func chatSource(_ ref: SessionRef) -> ChatSource`; `ChatStepsText.label(parts:errs:) -> String`.

- [ ] **Step 1: Viết test thất bại**

| Test | Phải đúng |
|---|---|
| `testLocalSessionUsesTheLog` | có `rows`: `.log`; không mục nào lấy tên session làm tin |
| `testRemoteOrMissingLogFallsBack` | máy khác, hoặc chưa có id session: `.activity`; không gọi `ccm:chat` cho máy khác |
| `testStepsLabelMatchesWindows` | cùng đầu vào và kết quả với `steps_read_as_one_sentence` ở W1 |
| `testOpenGroupStaysOpen`, `testMoreSteps` | như W1 |
| `testLongAnswersCarryTheCutNote` | `cut`: có `chat.cut` và nút mở Terminal |
| `testPlanAndFilesComeFromTheLog` | thẻ plan và file có đúng một bản, theo thứ tự của `rows` |

- [ ] **Step 2:** Run: `swift test --filter "ChatRowsTests|ChatPlanWiringTests"`. Expected: FAIL.
- [ ] **Step 3: Viết code** theo wireframe. `PlanFeed` chỉ còn chạy cho Inbox. Bám cuối, nút "Mới nhất" và tải thêm dùng `KitList` đang có; nếu `KitList` không giữ được vị trí khi chèn đầu thì mở rộng nó, không viết danh sách thứ hai. Thời gian và việc đang làm ở `ChatLive` lấy từ session cho tới khi M3 đưa `ChatState` vào. Xóa code timeline chỉ phục vụ session máy này.
- [ ] **Step 4:** Run lại Step 2, `swift test --filter "FeatureWorkspaceTests|AppShellTests|OrreryBridgeTests|OrreryUITests"`. Expected: không lỗi mới so với M0.
- [ ] **Step 5: Commit** `feat(mac): chat shows the real conversation`

### Task M3: Gửi, dừng, tin chờ

**Files:**
- Create: `apps/core/crates/ffi-swift/src/{chat_link,chat_dto}.rs`, `apps/mac/Sources/OrreryBridge/ChatLinkPort.swift`, `apps/mac/Sources/FeatureWorkspace/Model/ChatWorkModel.swift`
- Modify: `ffi-swift/src/{lib,handle,chat_log}.rs`, `Views/ChatComposer.swift`, `Model/ChatSend.swift`, `apps/mac/Sources/Router/AppModel+ChatSend.swift`, `apps/mac/Sources/AppShell/AppController.swift`
- Test: `apps/core/crates/ffi-swift/tests/chat_link.rs`, `apps/mac/Tests/FeatureWorkspaceTests/{ChatWorkTests,ChatSendTests}.swift`

**Interfaces:**
- Consumes: lõi đã gộp ở Cổng 2.
- Produces: DTO cùng tên trường với Hợp đồng, thêm hậu tố `Dto`; trên `ChatLogFfi`: `pending_add(echo, now_ms)`, `pending_sync(idle_since_ms, now_ms) -> bool`, `pending() -> Vec<PendingDto>`, `pending_next_check(idle_since_ms) -> Option<i64>`; và:

```rust
#[uniffi::export(with_foreign)] pub trait ChatObserver: Send + Sync { fn on_chat(&self, state: ChatStateDto); }
pub fn chat_open(&self, session: String, observer: Arc<dyn ChatObserver>) -> Result<Arc<ChatLinkFfi>, OrreryError>;
```

```swift
public protocol ChatWork: Sendable {
    func send(_ text: String) async -> ChatSentDto
    func answer(_ answer: ChatAnswerDto) async -> ChatResultDto
    func stop(since: String) async -> ChatResultDto
    func close()
}
public protocol ChatPort: Sendable {
    func open(session: String, onState: @escaping @Sendable (ChatStateDto) -> Void) async -> (any ChatWork)?
}
```

- [ ] **Step 1: Viết test Swift thất bại**, cùng tình huống với W2: `testOnlySentClearsTheDraft`, `testLateResultBelongsToTheOldSession`, `testPendingBubbleBecomesTheMessage`, `testMissingMessageIsNotResent`, `testDraftStaysTypableWhileAsking`, `testStopLocksUntilThePhaseChanges`, `testEscapeNeverStops`, `testHiddenChatClosesItsLink`, `testNewlinesReachTheCore` (`"a\nb"` tới `send` nguyên vẹn). `ChatSendTests` đổi: `.textOnly` không còn xóa nháp.
- [ ] **Step 2: Viết test Rust thất bại:** mỗi giá trị enum của lõi có một DTO khác nhau; thả `ChatLinkFfi` thì observer không được gọi nữa.
- [ ] **Step 3:** Run: `swift test --filter "ChatWorkTests|ChatSendTests"`. Expected: FAIL.
- [ ] **Step 4: Viết code.** Lệnh chặn chạy trong `Task.detached`. Bỏ `chatReply`, `chatTarget` và luật chặn khi đang bận; giữ `noticeTarget` và `FfiNoticeReply` cho toast, Inbox. Gỡ khung lồng khung ở ô nhập. `ChatLive` chuyển sang `ChatState.doing`.
- [ ] **Step 5:** Run lại Step 3, `cargo test --locked -j 4 -p ffi-swift`, và bộ lọc ở M2 Step 4. Expected: không lỗi mới so với M0.
- [ ] **Step 6: Commit** `feat(mac): send, queue and stop from chat`

### Task M4: Thẻ câu hỏi

**Files:** Create: `apps/mac/Sources/FeatureWorkspace/Views/{ChatAskCard,ChatAskChoices}.swift`, `Model/ChatAskModel.swift`; Test: `apps/mac/Tests/FeatureWorkspaceTests/ChatAskTests.swift`

**Interfaces:**
- Consumes: `ChatMenuDto`, `ChatWork.answer`.
- Produces: accessibility id trùng selector của W3.

- [ ] **Step 1: Viết test thất bại** cho đủ 8 tình huống của W3, tên dạng `testEveryKindDrawsItsCard`. Phần logic (khóa, phím số, dựng `ChatAnswerDto`) nằm trong `ChatAskModel` để test không cần dựng cửa sổ.
- [ ] **Step 2:** Run: `swift test --filter ChatAskTests`. Expected: FAIL.
- [ ] **Step 3: Viết code.** Phím 1 đến 9 bắt bằng focus của thẻ, không đăng ký phím tắt toàn cửa sổ. VoiceOver đọc: loại câu hỏi, lệnh, câu hỏi, rồi từng lựa chọn kèm trạng thái chọn.
- [ ] **Step 4:** Run: `swift test`, rồi `xcodegen generate && xcodebuild -project Orrery.xcodeproj -scheme Orrery -configuration Debug -jobs 4 -derivedDataPath build/DD -skipPackagePluginValidation build`. Expected: không lỗi mới so với M0; build thành công.
- [ ] **Step 5: Commit** `feat(mac): answer agent questions in chat`

---

# Phần E. QA

QA không sửa code sản phẩm. Kiểm theo spec trước, theo test của dev sau: với mỗi quy tắc an toàn, tự nghĩ một đầu vào dev chưa thử. "Test của dev đạt" chưa phải bằng chứng đủ; QA tự chạy lại.

### Task QW1: QA Win kiểm lõi

**Files:** Test: `apps/core/crates/host-core/src/services/chat/qa_tests.rs`

- [ ] **Step 1: Ghi mốc trước C1.** Run: `cargo test --locked -j 4 --workspace` trong `apps/core` và `cargo test --locked -j 4` trong `apps/win`. Ghi tên test lỗi. Lần chạy gần nhất trên Mac này `apps/win` có 6 test lỗi (trong đó có `chat_send`); xác nhận lại, không dùng con số cũ.
- [ ] **Step 2: Sau mỗi task C:** chạy lại test của task, đọc diff, đối chiếu từng dòng của mục tương ứng trong spec.
- [ ] **Step 3: Test chuỗi thao tác qua `FakeWorld`:** gửi, đang chạy, gửi thêm, câu hỏi hiện, trả lời, câu hỏi giống hệt, dừng. Assert toàn bộ danh sách phím theo thứ tự.
- [ ] **Step 4: Kiểm đường cũ:** `cargo test --locked -j 4 -p host-core services:: term_hub:: workspace::`. Expected: không lỗi mới; test cũ của toast, Inbox, Telegram, điện thoại không bị sửa. Dev có sửa assertion cũ thì báo lỗi mức chặn.
- [ ] **Step 5: Kiểm log:** tìm `eprintln!`, `println!`, `log::` trong `services/chat` và diff. Expected: không dòng nào in nội dung.
- [ ] **Step 6: Commit** test vào nhánh QA: `test(core): chat safety sequences`

### Task QW2: QA Win kiểm giao diện

- [ ] **Step 1:** Chạy lại test W1 đến W3; kiểm sáng, tối, cửa sổ hẹp, chỉ bàn phím bằng test hiện có dạng `scene_shots` và `ui_flows`. Gửi ảnh chụp cho điều phối.
- [ ] **Step 2:** So bảng chữ `vi`, `en` với bảng trong Hợp đồng. Run: `cargo test --locked -j 4 --test suite i18n_keys`. Expected: PASS.
- [ ] **Step 3:** Đối chiếu từng trạng thái của wireframe, ghi khác biệt.

### Task QM1 và QM2: QA Mac kiểm từng phần

- [ ] **QM1, sau M1 và M2:** chạy lại test; mở app Debug với `node scripts/demo-fixture.mjs`; so 6 trạng thái wireframe; mở một session dài có bảng, code và 57 bước; kiểm chuyển Chat và Terminal qua lại không để lại kết nối thừa.
- [ ] **QM2, sau M3 và M4:** dùng session thật bỏ đi của Claude và Codex. Kiểm gõ tiếng Việt bằng bộ gõ thật (Enter khi đang ghép chữ), VoiceOver, chỉ bàn phím. Xác nhận toast, Inbox vẫn trả lời như trước.
- [ ] Ghi test mới vào `apps/mac/Tests/FeatureWorkspaceTests/ChatQATests.swift`; commit `test(mac): chat acceptance cases`.

### Task QW3 và QM3: Nghiệm thu hai máy

**Files:** Create: `docs/qa/desktop-chat.md`

- [ ] **Step 1:** Mỗi QA chạy đủ 15 tình huống trong bảng "Nghiệm thu" của spec, đúng thứ tự, trên bản đã gộp ở Cổng 3. Mỗi dòng ghi: phiên bản agent, kết quả `đạt` / `lỗi` / `chưa thử`, bằng chứng (tên test, ảnh hoặc màn hình terminal).
- [ ] **Step 2:** QA Win ghi `chưa thử` cho mọi dòng chỉ mới chạy bằng test trên Mac. Chỉ đổi thành `đạt` sau khi có kết quả trên Windows thật.
- [ ] **Step 3:** Hai QA so bảng. Cùng màn hình terminal mà hai app cho kết quả khác nhau là lỗi, kể cả khi từng bên trông hợp lý.
- [ ] **Step 4:** Chuyển lỗi về dev theo quy trình bàn giao; chạy lại dòng bị lỗi và các dòng dùng cùng đường code.

## Phần spec và nơi thực hiện

| Mục spec | Task |
|---|---|
| Hiện hội thoại, cuộn, mất kết nối | C1, W1, M1, M2 |
| Gửi, đọc màn hình khi đang chạy, tin giữa lượt | C1, C2, C4, C7, W2, M3 |
| Dừng | C6, W2, M3 |
| Trả lời, xin quyền, plan | C2, C3, C5, W3, M4 |
| 8 Chat, chỉ pane đang hiện, gắn kết nối chỉ xem | C3, W1, M1 |
| Quy tắc an toàn, cần thử trước | K1, K2 |
| Đường trả lời cũ giữ nguyên, không log | C3, C5, QW1, QM2 |
| Bàn phím, trình đọc màn hình, sáng tối | W3, M4, QW2, QM2 |
| Nghiệm thu | QW3, QM3, K4 |
