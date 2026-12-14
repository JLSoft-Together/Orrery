# R2-power: chức năng cho người chạy nhiều project + nhiều agent (2026-12-14)

Phạm vi: 11 đề xuất mới, không trùng U1-U5 / F1-F18 trong `chot-2026-12-14.md`. Chỉ đọc, chưa code.

Đã có sẵn (không đề xuất lại): chip `.orrery/status.json` 1 dòng trên pane (`packages/shared/src/agentStatus.ts`, `apps/core/crates/core-desk/src/agent_status/status.rs:1-10`); MCP `who_is_editing` (`mcp/t_files.rs:166`, `apps/web/src/features/agent-tools/lib/whoIsEditing.ts:34`) và clash / overlap chip (`agentTouches.ts`); Compact handoff (§11x); Resources CPU / RAM / port theo session (`features/resources`); worktree tự setup + MCP `todo_*` (v111); Telegram: ghim 1 tin / topic, day summary, digest "done", `/status` `/tail` `/new` `/compact`, nút Allow / Deny / Esc / Last 20 lines, nút trả lời của `telegram_send` (`docs/claude-code-integration.md` §11an đến §11an-k, dòng 886-1010).

Kiểm `who_is_editing`: chỉ so các pane cùng repo / cùng worktree với main branch. Chưa phủ 2 agent ở 2 project khác nhau cùng sửa 1 thư viện dùng chung (symlink, module `lib.mjs`). Xem P-3.

Phát hiện phụ: `tele-bot.mjs` + `pipeline.mjs wait` của jin gửi nút OK / Sửa bằng bot riêng. Nếu dùng chung token với bot của Orrery thì 2 nơi `getUpdates` đụng nhau (409, Orrery đã có banner `pollConflict`, §11an-g). Xem P-9.

Dữ liệu jin đọc được từ Orrery (chỉ local, chỉ đọc):
- `<project>/.planning/pipeline.json`, `~/.jin/state/pipelines.json` (đăng ký tối đa 30 pipeline)
- `wp-pane.mjs status` (worktree `wp/<n>-<slug>`)
- `~/.jin/handoff/<project-slug>/*.md` (do hook `handoff-snapshot.js` ghi)
- `<project>/bug_pool/signatures.tsv`, `~/.jin/state/bug-sig-index.json`
- `~/.claude/jin/scripts/limits.mjs` (cap 90% CPU / RAM), `~/.jin/machine.json`
- glossary master `~/.claude/jin/claude/glossary/*.tsv`

Ngoại lệ nguyên tắc mới: chỉ P-8 và P-9 (bản phụ). Mọi mục khác chỉ đọc file local rồi hiện, không gửi prompt, không gọi LLM.

---

## P-1 Bảng Pipeline và WP
- Nhóm: A ; Mảng: Desktop (+ Điện thoại xem)
- Vì sao: chip trên pane chỉ có 1 dòng phase + progress (`pipeline.mjs:34-47` ghi `status.json` cho từng pane). Chạy 3 project x 4 WP thì không thấy tổng: đợt nào, gói nào xong, gói nào chờ chủ nhân.
- Đề xuất: tab "Pipeline" gom mọi `pipeline.json` của project đang mở + worktree `wp/*`: pha (todo / running / done / fail / waiting), đợt, pane đang chạy gói nào, số file đổi, kết quả check / merge. Hàng nào `waiting` nổi lên đầu với lý do (`gate` + `note`).
- Flow:
  1. Collector đọc `.planning/pipeline.json` khi file đổi (watch, không polling) và `git worktree list` khi pane `wp/*` đổi trạng thái.
  2. Nối mỗi `wp/<n>` với pane có cwd là worktree đó (đã có quan hệ cwd, cùng cách `agentStatus` nối).
  3. Bảng hiển thị cột Pha, Đợt, Pane, Trạng thái, Diff stat, Kết quả; click hàng = focus pane.
  4. Nút "Merge gói n" mở shell pane điền sẵn `node wp-pane.mjs merge n` (prefill, chủ nhân tự Enter).
- Dữ liệu có sẵn: `packages/shared/src/agentStatus.ts`, `apps/web/src/features/monitor/stores/agentStatus.ts`, `.planning/pipeline.json`, `~/.jin/state/pipelines.json`, worktree store `features/git`
- Công sức: M ; Rủi ro / nguyên tắc: chỉ đọc; `args` trong pipeline.json có thể chứa đường dẫn riêng hoặc secret nên đi qua `maskSecrets`, cắt 200 ký tự; file > 64 KB bỏ qua. Không tự chạy merge (không thêm ngoại lệ).
- Gợi ý mockup: lưới kiểu Kanban, cột = pha, thẻ = gói WP có avatar pane và vạch tiến độ.

## P-2 Subagent tree theo thời gian
- Nhóm: A ; Mảng: Desktop
- Vì sao: Orrery vẽ quan hệ main to sub-agent (`apps/web/src/features/map/components/AgentMap.vue`) nhưng là ảnh tức thời; không trả lời "subagent nào chạy lâu nhất / chạy chồng với ai". Transcript đã có sidechain (`core-transcript/src/state.rs`, `tracker/view.rs`).
- Đề xuất: dạng Gantt cho 1 session hoặc 1 đợt: mỗi subagent là 1 thanh (bắt đầu, kết thúc, model, trạng thái), xếp theo main agent; hover hiện số tool call, file đã chạm; thanh dài bất thường tô cảnh báo.
- Flow:
  1. Chọn session trong Map, chuyển nút "Cây / Thời gian".
  2. Thanh chạy realtime theo `tool.span` của Task / Agent.
  3. Hover = tóm tắt (thời lượng, tool đếm theo loại, file `path` + `access`).
  4. Click thanh = nhảy tới lượt đó trong transcript viewer.
- Dữ liệu có sẵn: `core-transcript/src/tracker/view.rs`, `tool.span` (§11ar, đã có `path` + `access`), `AgentMap.vue`
- Công sức: M ; Rủi ro / nguyên tắc: chỉ dùng dữ liệu đã chuẩn hoá; không hiện token nếu không có số đáng tin (Hard rules); vẽ canvas / SVG ảo hoá khi > 200 thanh để giữ hiệu năng.
- Gợi ý mockup: trục thời gian ngang, mỗi main agent 1 làn, subagent là thanh con màu theo trạng thái.

## P-3 Cảnh báo đụng file xuyên project
- Nhóm: A ; Mảng: Desktop + Điện thoại (push)
- Vì sao: `who_is_editing` chỉ trả pane cùng repo / worktree (`whoIsEditing.ts:31-37`). Người chạy nhiều project hay sửa chung 1 thư viện (module `lib.mjs`, `core/` dùng chung, monorepo con) nên 2 agent ở 2 repo vẫn đạp nhau mà radar không thấy.
- Đề xuất: mở rộng so sánh theo đường dẫn thật (realpath): cùng file vật lý, cùng module `jin-library`, hoặc cùng thư mục được symlink. Chip đỏ "2 agent cùng sửa X" kèm nút "Mở 2 diff cạnh nhau". Kiểm lại `who_is_editing` có trả đúng khi 2 pane dùng chung checkout nhưng khác `cwd` con.
- Flow:
  1. `tool.span` Edit / Write của pane A ghi vào `agentTouches` theo realpath.
  2. Pane B chạm cùng realpath trong 10 phút thì bật cảnh báo, toast + chip trên cả hai pane.
  3. Nút "Diff cạnh nhau" mở 2 diff của 2 pane; nút "Nhắn pane B" prefill (không submit) câu "A đang sửa X".
  4. MCP `who_is_editing` nhận thêm trường `crossProject: true`.
- Dữ liệu có sẵn: `apps/web/src/features/agent-tools/stores/agentTouches.ts`, `lib/whoIsEditing.ts`, `core-desk/src/mcp/t_files.rs`, `tool.span`
- Công sức: M ; Rủi ro / nguyên tắc: đường dẫn tuyệt đối đã là ngoại lệ có sẵn (§11ar); không lộ nội dung file; chỉ cảnh báo, không khoá file.
- Gợi ý mockup: banner đỏ trên 2 pane với tên pane còn lại và đường dẫn file ngắn gọn.

## P-4 Handoff 1 chạm
- Nhóm: A ; Mảng: Desktop + Điện thoại
- Vì sao: hook `handoff-snapshot.js` đã ghi `~/.jin/handoff/<project>/<stamp>-end-clear.md` mỗi lần `/clear`, compact, thoát. Orrery chưa biết các file này nên chủ nhân vẫn gõ tay "đọc handoff rồi làm tiếp". Compact của Orrery (§11x) chỉ cho session đang sống.
- Đề xuất: mục "Làm tiếp" trong rail project: liệt kê 5 snapshot mới nhất (giờ, loại, dòng đầu tóm tắt). Bấm = mở pane Claude đúng cwd, điền sẵn dòng "đọc <đường dẫn handoff> rồi làm tiếp" (prefill, không submit).
- Flow:
  1. Bấm project, thấy chip "Có handoff 2 giờ trước".
  2. Mở popover: xem trước 15 dòng đầu (đã mask).
  3. Bấm "Làm tiếp" gọi `workspace.openSession` với `prefill` (source `menu`, không submit).
  4. Chủ nhân Enter hoặc sửa câu rồi Enter.
- Dữ liệu có sẵn: `~/.jin/handoff/<project-slug>/*.md`, `~/.claude/jin/claude/hooks/handoff-snapshot.js`, cổng `workspace.openSession` (§11ao)
- Công sức: S ; Rủi ro / nguyên tắc: chỉ đọc; slug thư mục suy từ cwd (`Users-jin-work-web-Orrery`), file ngoài thư mục handoff bị từ chối; prefill đúng nguyên tắc "chỉ điền sẵn".
- Gợi ý mockup: popover 5 dòng, mỗi dòng giờ + loại (clear / compact) + nút "Làm tiếp".

## P-5 Đồng hồ tài nguyên và slot agent
- Nhóm: A ; Mảng: Desktop (+ Telegram `/load`)
- Vì sao: jin giữ máy tối đa 90% CPU / RAM, số subagent song song max `JIN_MAX_SUBAGENTS` (`limits.mjs:6-20`, hook `resource-guard.js` chặn khi quá). Orrery có CPU / RAM theo session (`features/resources`) nhưng không có "còn mấy slot", cũng không cho biết vì sao agent đứng im (bị guard chặn).
- Đề xuất: thanh trên cùng gồm CPU %, RAM %, "agent 7 / 10 slot", vạch đỏ ở 90%. Khi một pane `waiting` vì resource-guard thì ghi "chờ tài nguyên" thay vì "idle". Khác F4 (F4 ngủ pane khi nặng): P-5 chỉ hiển thị và giải thích, không hành động.
- Flow:
  1. Đọc cap từ `limits.mjs --json` một lần khi mở app (và khi `machine.json` đổi).
  2. Lấy CPU / RAM từ Resources store hiện có, đếm pane agent đang `working`.
  3. Thanh đổi màu 70% (vàng) / 90% (đỏ), tooltip chia theo project.
  4. Tuỳ chọn gửi `/load` trên Telegram: 1 dòng CPU, RAM, slot.
- Dữ liệu có sẵn: `apps/web/src/features/resources/stores/resources.ts`, `~/.claude/jin/scripts/limits.mjs`, `~/.jin/machine.json`
- Công sức: S ; Rủi ro / nguyên tắc: 1 timer UI dùng chung, không polling thêm (dùng nhịp Resources đã có); cần xác minh `resource-guard.js` có để lại log nào đọc được không, nếu không thì chỉ suy "chờ tài nguyên" từ ngưỡng.
- Gợi ý mockup: dải 3 đồng hồ nhỏ ở title bar, bấm mở bảng theo project.

## P-6 Bảng điều khiển nhiều project trên Telegram
- Nhóm: B ; Mảng: Telegram
- Vì sao: ghim 1 tin mỗi topic chỉ là chữ (§11an-j, dòng ~981-992); không có chỗ nhìn mọi project cùng lúc và bấm hành động ở General. `/status` trả text, `/new` chọn project nhưng không có bảng sống.
- Đề xuất: lệnh `/board` (và 1 tin ghim ở General) liệt kê mỗi project 1 hàng: biểu tượng trạng thái (chờ / chạy / rảnh), số pane, phase pipeline nếu có (P-1). Mỗi hàng có nút: Tail, Mở project, Stop, Tắt tiếng 2 giờ.
- Flow:
  1. Gõ `/board` trong General (hoặc bật ghim).
  2. Bot gửi 1 tin, chỉnh sửa tại chỗ theo nhịp 60 s của `pinTick`.
  3. Bấm "Tail" trả 30 dòng cuối đã mask (đường `tl` sẵn có); "Stop" dùng nút xác nhận `stop` sẵn có.
  4. "Tắt tiếng 2 giờ" chặn episode done / waiting của project đó, vẫn cho cảnh báo lỗi.
- Dữ liệu có sẵn: `core-desk/src/telegram/buttons.rs`, `ticks.rs`, `commands.rs`, `callback.rs`, pin store trong `telegram.json`
- Công sức: M ; Rủi ro / nguyên tắc: không ngoại lệ mới (nút dùng lại hành động đã cho phép: tail, stop có xác nhận, status); chỉ chủ nhân đã ghép (`roleOf === 'owner'`); giới hạn 8 hàng / tin, vượt thì chia trang; `callback_data` <= 64 byte.
- Gợi ý mockup: tin Telegram dạng bảng 1 hàng / project, dưới mỗi hàng 3-4 nút nhỏ.

## P-7 Tóm tắt theo giờ có chọn lọc
- Nhóm: B ; Mảng: Telegram + Điện thoại
- Vì sao: day summary chỉ gửi 1 lần / ngày (§11an-b), digest gộp "done" của 1 session (§11an-g). Chạy nhiều agent suốt ngày thì cần mốc ngắn hơn, nhưng chỉ khi có đổi.
- Đề xuất: "Bản tin theo giờ" (tuỳ chọn: 1 / 2 / 4 giờ, mặc định tắt): chỉ gửi khi có thay đổi: số gói xong, phase pipeline mới, số lần chờ chủ nhân chưa trả lời, lỗi run. Không có thay đổi thì im.
- Flow:
  1. `tick` 60 s so snapshot counters hiện tại với snapshot lần gửi trước.
  2. Có khác biệt thì gửi 1 tin ngắn (<= 8 dòng), gom theo project.
  3. Tin kèm nút "Mở bảng" (P-6) và "Việc chờ tôi" (liệt kê hàng chờ trả lời).
  4. Tuân quiet hours của Telegram.
- Dữ liệu có sẵn: `core-desk/src/telegram/ticks.rs`, `report.rs`, `episodes.rs`, `clock.rs`, quiet hours trong `telegram.json`
- Công sức: S ; Rủi ro / nguyên tắc: không ngoại lệ; đếm số, không gửi nội dung câu trả lời trừ khi `includeReply` bật; chống spam bằng "im khi không đổi" và min 1 giờ.
- Gợi ý mockup: tin 6 dòng: "14:00 | Orrery: 3 gói xong, 1 chờ bạn | App B: v2 w3 chạy".

## P-8 Mẫu trả lời nhanh trên Telegram
- Nhóm: B ; Mảng: Telegram + Điện thoại
- Vì sao: tin "waiting" chỉ có Allow / Deny / Esc / Last 20 lines (§11an-j). Khi agent hỏi tự do (không phải menu) thì chủ nhân phải gõ lại "ok tiếp", "chạy test đi" trên điện thoại cho từng project.
- Đề xuất: chủ nhân định nghĩa 3-6 mẫu ngắn (nhãn + nội dung) trong Settings; bot gắn thành nút dưới tin waiting kiểu hỏi tự do và tin done. Bấm nút = gõ nội dung vào pane đó.
- Flow:
  1. Settings › Telegram › "Mẫu trả lời": thêm nhãn "OK tiếp" / nội dung "ok, tiếp tục".
  2. Khi session waiting (không phải permission), tin có hàng nút mẫu.
  3. Bấm nút: kiểm pane còn đúng `since` (như `keysReady`), gõ nội dung, báo "đã gửi".
  4. Hết hạn thì trả "không còn hợp lệ".
- Dữ liệu có sẵn: `core-desk/src/telegram/buttons.rs`, `callback.rs`, `text_act.rs`, cơ chế `session.answer` (§11an-k)
- Công sức: S ; Rủi ro / nguyên tắc: **cần ngoại lệ mới**: "chạm nút mẫu do chủ nhân tự soạn thì gõ nội dung vào pane" (mở rộng ngoại lệ 4 vốn chỉ phủ nút do agent đính kèm). Phải ghi vào `docs/core-principle.md` trước khi làm. Giữ ràng buộc: chỉ owner, nội dung mẫu tối đa 200 ký tự, không tự gửi khi pane đang chờ permission.
- Gợi ý mockup: dưới tin waiting 1 hàng nút nhỏ "OK tiếp | Chạy test | Giải thích ngắn".

## P-9 Nút duyệt pipeline qua bot của Orrery
- Nhóm: B ; Mảng: Telegram
- Vì sao: `pipeline.mjs wait <gate>` hiện nhờ bot Telegram gửi nút OK / Sửa (`pipeline.mjs` đầu file); đó là bot riêng của jin. Hai bot cùng token sẽ đụng `getUpdates` (409, §11an-g), hai bot khác nhau thì chủ nhân có 2 chỗ nhận tin. Orrery đã có luồng nút `telegram_send` (§11an-k) đúng việc này.
- Đề xuất: khi `pipeline.json` chuyển `waiting`, Orrery gửi vào topic của project 1 tin "chờ duyệt: <gate>" với nút OK / Sửa / Dừng. Cách không cần ngoại lệ: skill gọi `telegram_send` với `buttons` (agent đính kèm, ngoại lệ 5 đã có). Cách tự động hơn: Orrery tự gắn nút từ `pipeline.json`, cần ngoại lệ mới.
- Flow:
  1. Agent chạy `pipeline.mjs wait gate "cần chủ nhân gì"` rồi gọi `telegram_send {text, buttons:[OK, Sửa, Dừng]}`.
  2. Chủ nhân bấm OK trên điện thoại.
  3. Orrery gõ giá trị nút vào pane (như hôm nay), agent chạy `pipeline.mjs answer`.
  4. Chip trên pane đổi từ "chờ chủ nhân" sang phase kế.
- Dữ liệu có sẵn: `~/.claude/jin/scripts/pipeline.mjs`, `~/.claude/jin/scripts/tele-bot.mjs`, `core-desk/src/telegram/callback.rs`, `.orrery/status.json`
- Công sức: S (cách agent đính nút) / M (Orrery tự gắn) ; Rủi ro / nguyên tắc: khuyến nghị cách S, không cần ngoại lệ. Cách M cần ghi ngoại lệ "Orrery tự gắn nút từ `pipeline.json waiting`" trước khi làm. Cần chốt với chủ nhân: bỏ bot riêng của jin hay chỉ dùng Orrery khi app đang chạy.
- Gợi ý mockup: tin "Chờ duyệt: gate design, w2" với 3 nút OK / Sửa / Dừng.

## P-10 Nhắc "lỗi này đã gặp" từ bug_pool
- Nhóm: C ; Mảng: Desktop + Telegram
- Vì sao: `bug_pool/signatures.tsv` có regex chữ ký lỗi + tags + file bug + sửa 1 dòng (ví dụ `insertReplacementText|IME tiếng Việt...` trỏ `ui/terminal-vietnamese-ime`); jin còn chỉ mục chéo project `~/.jin/state/bug-sig-index.json`. Hôm nay chỉ hook của Claude tra; Orrery thấy lỗi lặp lại ở nhiều pane mà không nối được.
- Đề xuất: khi dòng lỗi (tin lỗi của run, kết quả tool lỗi, 20 dòng cuối pane) khớp 1 chữ ký thì hiện chip "Đã gặp: <tên bug> (lần 3 trong 7 ngày)" với sửa 1 dòng; bấm mở file bug trong Workspace. Telegram: tin run failure thêm 1 dòng "đã gặp: ...".
- Flow:
  1. Nạp `signatures.tsv` của project (cache, nạp lại khi file đổi) và `bug-sig-index.json`.
  2. Quét chỉ khi có sự kiện lỗi (run `failed`, tool error, episode), không quét liên tục; regex biên dịch 1 lần, giới hạn thời gian mỗi lần.
  3. Khớp thì tăng bộ đếm local (project, signature, ngày) và hiện chip.
  4. Bấm chip: `open_in_workspace` file `bug_pool/<file>.md`.
- Dữ liệu có sẵn: `bug_pool/signatures.tsv`, `~/.jin/state/bug-sig-index.json`, `core-desk/src/telegram/runs.rs`, `ci.rs`, `paneSnapshots.ts`
- Công sức: M ; Rủi ro / nguyên tắc: chỉ local, không gọi LLM; dữ liệu đi qua `maskSecrets`; regex do người dùng viết phải có timeout / giới hạn độ dài (chống ReDoS); đây là gợi ý, không tự sửa gì.
- Gợi ý mockup: chip vàng dưới lỗi: "Đã gặp 3 lần: IME Telex | sửa: installReplacementIme".

## P-11 Tra thư viện và glossary của jin
- Nhóm: C ; Mảng: Desktop
- Vì sao: `lib.mjs find <từ>` có thư viện code dùng lại; `glossary.mjs check <file> --all` bắt từ bị bỏ; cả hai chỉ chạy từ CLI. Orrery đã có palette, ChangesPane và Explorer nhưng không nối.
- Đề xuất: (a) palette lệnh "Tra thư viện jin": gõ từ khoá, hiện module khớp (id, mô tả, nền tảng); chọn thì mở shell pane điền sẵn `node ~/.claude/jin/scripts/lib.mjs show <id>`. (b) ChangesPane có chip "Từ cấm: 3" cho file `.md`, `.json` i18n vi đang đổi, bấm xem từng chỗ kèm từ thay thế theo `glossary/*.tsv`.
- Flow:
  1. Mở palette, gõ `lib redux` hoặc từ khoá.
  2. Kết quả đọc từ chỉ mục local của `lib-search.mjs` (đọc file, không chạy mạng).
  3. Chọn module: prefill lệnh `lib.mjs show <id>` trong shell pane (chủ nhân Enter).
  4. ChangesPane quét file đổi với bảng `glossary/*.tsv` (cặp strict trước), hiện danh sách.
- Dữ liệu có sẵn: `~/.claude/jin/scripts/lib-search.mjs`, `lib-synonyms.json`, `~/.claude/jin/claude/glossary/*.tsv`, `apps/web/src/features/git` (ChangesPane)
- Công sức: M ; Rủi ro / nguyên tắc: chỉ đọc local, không chạy mạng, không gọi LLM; quét glossary chỉ trên file đổi, bỏ qua phần trong backtick / ngoặc kép như `glossary.mjs check`; dùng Rust đọc 1 lần, không polling. Nếu định dạng chỉ mục của jin đổi thì Orrery phải bỏ qua lặng lẽ (unknown fields ignored).
- Gợi ý mockup: palette 3 kết quả (id, nền tảng, mô tả 1 dòng) và chip "Từ cấm 3" ở đầu ChangesPane.

---

## Thứ tự gợi ý
1. P-4, P-7, P-5, P-9 (cách S): S, giá trị cao, không ngoại lệ.
2. P-1, P-6, P-10: M, nền cho nhau (P-6 dùng phase của P-1; P-10 dùng chữ ký của bug_pool).
3. P-2, P-3, P-11: M, làm sau khi hiệu năng đã ổn.
4. P-8: chờ chủ nhân chốt ngoại lệ mới (ghi vào `docs/core-principle.md`) rồi mới làm.
