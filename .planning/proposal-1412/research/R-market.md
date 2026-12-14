# R-market: thị trường công cụ quản lý / giám sát / điều khiển AI coding agent (tới 14/12/2026)

Phương pháp: WebSearch + vài WebFetch, 14/12/2026. Nhiều nguồn là blog so sánh do chính vendor viết, nên độ tin cậy trung bình. Mục nào chưa kiểm được ghi "chưa rõ". Không kiểm tra giá, số user, trạng thái bảo trì chi tiết.

## 1. Bảng so sánh

| Sản phẩm | Nền tảng | Tính năng nổi bật | Điểm UX đáng học | Nguồn |
|---|---|---|---|---|
| Claude Code Desktop (redesign 14/4/2026) | Desktop (Mac/Win) | Sidebar mọi session, mỗi session 1 worktree, tasks pane theo dõi subagent và lệnh nền, diff view comment theo dòng, side chat, terminal + editor + preview | Sidebar lọc theo status / project / environment; auto-archive khi PR merge hoặc đóng; 3 chế độ xem Verbose / Normal / Summary; pane kéo thả | [blog](https://claude.com/blog/claude-code-desktop-redesign), [quickstart](https://code.claude.com/docs/en/desktop-quickstart) |
| Claude Code Remote Control + app Claude mobile | Phone, browser (claude.ai/code) | Tiếp tục session chạy local từ phone; code và file vẫn ở máy; đồng bộ hội thoại, tiến độ subagent và workflow giữa terminal / browser / phone; `/mobile` hiện QR | Một session, nhiều thiết bị cùng gõ; QR mở đúng app store. Hạn chế: máy phải bật, lệnh TUI như /plugin, /resume không chạy, không chọn Bypass permissions từ app; cần tài khoản Claude, không hỗ trợ API key only | [Remote Control](https://code.claude.com/docs/en/remote-control), [mobile](https://code.claude.com/docs/en/mobile) |
| OpenAI Codex trong ChatGPT mobile | iOS, Android (preview từ 14/5/2026); host: Codex app macOS | Xem mọi thread, duyệt output, approve lệnh, đổi model, trả lời câu hỏi làm rõ; relay an toàn, file / credential ở lại máy host | Phone là remote cho máy thật; Windows host "coming soon" (theo trang OpenAI, chưa kiểm thêm) | [OpenAI](https://openai.com/index/work-with-codex-from-anywhere/) |
| Cursor iOS app + web (PWA) | iOS (public beta, 2026), web / PWA từ 6/2025; Android chưa thấy công bố | Điều khiển agent cloud và agent trên máy; inbox gom agent từ mọi nơi; diff theo file thay vì workspace đầy đủ | Inbox tự gom; secrets và environment chỉ cấu hình trên web; mobile giữ gọn, không cố làm editor | [Cursor blog](https://cursor.com/blog/ios-mobile-app), [docs](https://docs.cursor.com/background-agent/web-and-mobile), [TechRepublic](https://www.techrepublic.com/article/news-spacex-cursor-ai-coding) |
| Happy (Happy Coder, slopus/happy) | iOS, Android, web (Expo) + CLI wrapper + server | Chạy `happy` thay `claude`, `happy codex` thay `codex`; E2E encrypt (TweetNaCl theo App Store); push khi agent cần permission; có fork như Happier | Push "cần quyền"; chuyển local sang remote mode khi cầm phone. Mô hình wrapper CLI, khác Orrery (quan sát tiến trình có sẵn). Độ tin cậy mã hoá chưa tự kiểm code | [GitHub](https://github.com/slopus/happy), [App Store](https://apps.apple.com/app/id6748571505) |
| Omnara | iOS, web; agent chạy máy user | Monitor tiến độ, review diff, approve từ phone; push chỉ khi cần input; voice mode. README nói đã chuyển sang nền tảng voice-first mới trên Claude Agent SDK, dashboard bản cũ chỉ tới hết 2025 | Push ít mà đúng lúc; voice khi đi bộ. Tính năng hiện tại và giá: chưa rõ | [GitHub](https://github.com/omnara-ai/omnara), [App Store](https://apps.apple.com/app/id6748426727) |
| Conductor | macOS (Claude Code, Codex, Cursor); có "Conductor Cloud" (chưa fetch được trang, chưa rõ chi tiết) | Mỗi agent một git worktree, dashboard song song | Mô hình "workspace = worktree" dễ hiểu; blog so sánh coi là chuẩn cho workflow Mac | [Augment so sánh](https://www.augmentcode.com/tools/intent-vs-conductor-macos-agent-orchestrators), [DEV so sánh](https://dev.to/agentiknet/9-coding-agent-orchestrators-honestly-compared-dated-sourced-and-one-of-them-is-mine-3kpk) |
| Crystal | Desktop | Multi-session worktree | Theo 1 blog: deprecated 2/2026, chuyển sang Nimbalyst (đóng, trả phí). Chưa kiểm nguồn gốc | [Crystl blog](https://crystl.dev/blog/best-ai-agent-orchestration-tools/) |
| Sculptor (Imbue) | macOS, Linux | Mỗi agent trong container riêng (Claude, Codex) | Cô lập container thay worktree, giảm rủi ro agent phá máy. Chi tiết khác: chưa rõ | [agentsroom](https://agentsroom.dev/blog/best-multi-agent-coding-tools) |
| Vibe Kanban | Web UI local | Bảng kanban, giao task cho agent, worktree | Bloop đóng 4/2026, còn open source cộng đồng; 1 nguồn cảnh báo chạy mặc định với `--dangerously-skip-permissions` / `--yolo` | [aimultiple](https://aimultiple.com/coding-agent-orchestrator), [dev.to](https://dev.to/battyterm/choosing-an-ai-agent-orchestrator-in-2026-a-practical-comparison-i0k) |
| Terragon | Cloud background agent | Chạy Claude Code, Codex trên cloud | Đã đóng: repo OSS ghi snapshot 16/1/2026. Lý do chưa rõ | [README](https://raw.githubusercontent.com/terragon-labs/terragon-oss/main/README.md) |
| Warp (Agent Management Panel + Oz) | Desktop + web (Runs page chạy được trên mobile) | Panel theo dõi agent local và cloud, lọc theo source / ngày / creator / status; notification mailbox (chuông) + native system alert | Hộp thư thông báo gom một chỗ; Runs page dùng được trên phone | [Warp docs](https://docs.warp.dev/agent-platform/cloud-agents/managing-cloud-agents/), [notifications](https://docs.warp.dev/agent-platform/capabilities/agent-notifications.md) |
| Zed (Parallel Agents + Terminal Threads) | Desktop | Threads Sidebar, mỗi thread một agent riêng (ACP); từ 5/2026 chạy `claude` / `codex` terminal thành thread được quản lý | Terminal agent trở thành thread trong sidebar chung, hướng giống Orrery (quan sát CLI có sẵn) | [Parallel agents](https://zed.dev/blog/parallel-agents), [Terminal Threads](https://zed.dev/blog/terminal-threads) |
| claude-squad và dashboard tmux (agent-of-empires, pitboss, atm) | Terminal (TUI) | Nhiều session Claude / Codex / Gemini, mỗi cái một workspace git, sống trong tmux | Đóng dashboard agent vẫn chạy; ATM là dashboard mọi agent trong tmux | [claude-squad](https://raw.githubusercontent.com/smtg-ai/claude-squad/main/README.md), [ATM](https://docs.rs/crate/atm/0.2.0) |
| ccusage và họ menu bar (CCTray, ouroburn, Pacer, BurnRate, Claude Usage Monitor) | CLI, macOS menu bar, widget, Raycast | Cost, burn rate (token / phút), % limit 5 giờ / tuần, thời gian còn lại; ouroburn đọc transcript trực tiếp | Widget home screen / Notification Center cho pacing; icon menu bar xoay giữa cost / burn rate / thời gian còn lại | [Raycast ccusage](https://www.raycast.com/nyatinte/ccusage), [ouroburn](https://awesome.ecosyste.ms/projects/github.com%2Fsheldonhull%2Fouroburn), [Pacer](https://ericandrechek.github.io/Pacer/) |

Chưa kiểm được: Gemini CLI mobile / desktop manager riêng, Terminal workflow của Sculptor, giá và số user của mọi sản phẩm trên.

Nhận xét nhanh: Anthropic (Remote Control), OpenAI (Codex mobile) và Cursor đã có phone remote chính chủ, nên khoảng trống của bên thứ ba thu hẹp. Chỗ Orrery còn lợi thế: đa agent (Claude + Codex) trong một nơi, local-only, không cần tài khoản vendor, quan sát cả session không do mình spawn, Windows host (Codex mobile mới có macOS host theo trang OpenAI), Telegram, disk manager.

## 2. Pattern Orrery chưa có hoặc làm kém hơn

Lưu ý: tôi không rà code Orrery chi tiết, chỉ dựa vào mô tả task và CLAUDE.md. Pattern nào Orrery đã có một phần thì ghi "kiểm lại".

### Desktop

**D1. Auto-archive session theo vòng đời PR / git**
- Ai làm: Claude Code Desktop (archive khi PR merge hoặc đóng).
- Giá trị: danh sách session luôn là việc đang sống, không phải dọn tay.
- Orrery làm khác: đã đọc git state trong ChangesPane, chỉ cần quy tắc "session idle + branch đã merge thì gom vào nhóm Đã xong", chỉ thay đổi hiển thị, không xoá gì, không gọi API.

**D2. Mức chi tiết Verbose / Normal / Summary cho luồng tool**
- Ai làm: Claude Code Desktop.
- Giá trị: người giám sát nhiều session cần "chỉ kết quả", lúc debug mới cần full tool span.
- Orrery làm khác: gắn mức chi tiết theo từng pane + preset toàn cục; Summary dùng dữ liệu có sẵn từ `tool.span`, không thêm LLM.

**D3. Hộp thư thông báo thống nhất (notification mailbox)**
- Ai làm: Warp (chuông + native alert), Cursor (inbox).
- Giá trị: lỡ toast thì vẫn tìm lại được; gom "cần duyệt", "xong", "lỗi" một chỗ.
- Orrery: CLAUDE.md nhắc "Inbox row button" (v117), nên có nền; kiểm lại xem Inbox đã có lọc theo loại, nhóm theo project, đánh dấu đã đọc, và đồng bộ trạng thái đã đọc sang phone chưa.

**D4. Burn rate / limit pacing kiểu widget**
- Ai làm: họ ccusage (CCTray, Pacer, BurnRate).
- Giá trị: người dùng quan tâm "còn bao lâu hết limit", đây là nhu cầu lớn trong cộng đồng.
- Orrery làm khác: chỉ làm khi có dữ liệu đáng tin (hard rule "không hiện token nếu không chắc"); đọc transcript local như ouroburn, hiển thị tray / widget Android; ghi rõ "ước lượng" khi thiếu dữ liệu. Chưa rõ Orrery hiện hiển thị usage tới đâu.

### Điện thoại

**P1. Push chỉ khi cần người, kèm hành động ngay trên thông báo**
- Ai làm: Omnara (chỉ push khi cần input), Happy (push khi cần permission), Codex mobile (approve lệnh).
- Giá trị: ít thông báo nhưng đúng; duyệt ngay từ notification.
- Orrery: đã có push choice button từ v113. Đề xuất: ngưỡng gộp (nhiều pane cùng chờ thì 1 push), quiet hours, ưu tiên theo project; không thêm nội dung nhạy cảm.

**P2. Diff review kiểu thẻ theo file trên phone**
- Ai làm: Cursor iOS, Omnara, Claude Code (comment theo dòng).
- Giá trị: duyệt thay đổi trên màn nhỏ mà không cần desktop.
- Orrery làm khác: thẻ từng file, vuốt qua lại, đánh dấu "đã xem", collapse hunk lớn; chỉ đọc, hành động hợp lệ là bấm gửi phím (đúng ngoại lệ hiện có). Chưa rõ app Android hiện đã có diff chưa (kiểm lại).

**P3. Widget / tile trạng thái và pacing**
- Ai làm: Pacer (home screen, Notification Center widget).
- Giá trị: nhìn lướt "mấy agent đang chạy / chờ duyệt".
- Orrery: CLAUDE.md đã nhắc dữ liệu cho widget / tile (v113), nên kiểm lại UX tile Quick Settings và widget màn hình chính; thêm Live Notification / ongoing notification khi có agent chờ.

**P4. Một session nhiều thiết bị cùng thấy, thao tác đồng bộ**
- Ai làm: Claude Remote Control (terminal, browser, phone cùng gõ).
- Giá trị: không có "thiết bị chính"; chuyển tay mượt.
- Orrery: kiểm lại khi 2 phone + desktop cùng mở một pane: cursor, input draft, chống gõ trùng; hiện chip "đang có thiết bị khác điều khiển".

### Web relay

**R1. Thiết bị tin cậy + tách nơi cấu hình nhạy cảm**
- Ai làm: Codex mobile (relay giữ máy "trusted machines reachable", credential ở host); Cursor (secrets cấu hình trên web).
- Giá trị: relay không bao giờ thấy nội dung, quản trị thiết bị rõ.
- Orrery làm khác: màn Devices có danh sách thiết bị đã ghép, lần cuối online, thu hồi từng máy, và hiển thị rõ "relay chỉ thấy ciphertext" kèm fingerprint để đối chiếu. Đã có E2E (v97), phần cần soát là UX quản trị và minh bạch.

**R2. PWA cài được, dùng trình duyệt thay app**
- Ai làm: Cursor (PWA iOS / Android); Claude (claude.ai/code).
- Giá trị: máy khách không cài app, mở link là vào (đặc biệt iOS vì Orrery mới có Android).
- Orrery: đã có PWA; đề xuất đưa PWA lên ngang Android: Web Push, install prompt, offline shell, "stale" rõ ràng khi relay mất kết nối. Mức hiện tại của PWA: chưa kiểm.

**R3. Trang trạng thái chỉ đọc có link chia sẻ có hạn (view-only)**
- Ai làm: Warp Runs page chạy trên mobile (không phải đúng link chia sẻ; ý này là gợi ý mở rộng, chưa thấy sản phẩm nào làm đúng).
- Giá trị: gửi cho đồng nghiệp xem tiến độ mà không trao quyền gõ.
- Orrery làm khác: link view-only mã hoá, hết hạn, không thể gõ; nằm ngoài nguyên tắc ngoại lệ hiện tại nên cần ghi trước vào `docs/core-principle.md` nếu làm.

## 3. Xu hướng UI/UX 2026 cho dev tool

1. **Sidebar thread / session là trung tâm, không phải editor**: Claude Code Desktop, Zed Threads Sidebar, Warp Agent Management Panel đều đặt danh sách agent làm trục điều hướng, lọc theo status / project.
2. **Terminal agent được "quản lý hoá"**: Zed Terminal Threads, claude-squad và dashboard tmux cho thấy hướng bọc CLI có sẵn thay vì thay thế; hợp với triết lý quan sát của Orrery.
3. **Hộp thư duyệt quyền (approval inbox) và push có hành động**: Happy, Omnara, Codex mobile, Cursor inbox; xu hướng "agent xin, người duyệt từ bất kỳ đâu".
4. **Diff review kiểu thẻ + comment theo dòng, giảm tải thông tin**: Claude Code diff viewer cho changeset lớn, Verbose / Normal / Summary, Cursor mobile chỉ hiện diff theo file.
5. **Cô lập theo worktree / container làm mặc định**: Conductor, Claude Code Desktop (worktree tự động), Sculptor (container). Giao diện nên cho thấy rõ session nào thuộc worktree / branch nào.

Phụ: pacing / limit widget (họ ccusage) là xu hướng riêng của cộng đồng người dùng subscription; nhiều dự án indie đóng cửa trong 2026 (Terragon, Vibe Kanban, Crystal), cho thấy tính năng orchestrator dần bị vendor lớn hấp thụ, còn lợi thế bền là local-only, đa agent, riêng tư.
