# win-term: phím, chuột, clipboard của terminal

| Symbol | Vai trò |
|---|---|
| `apps/win/src/term/clip.rs::clip_key` | Shift + Enter / Ctrl + Enter = xuống dòng, Ctrl + C, Ctrl + V (chỉ Windows, Linux) |
| `clip.rs::on_clip_key` | pane agent: gửi LF; Ctrl + C chỉ copy khi có vùng chọn rồi bỏ chọn, không có thì `^C` đi qua |
| `clip.rs::paste` | file (đường dẫn, bọc ngoặc kép khi có khoảng trắng), chữ, rồi ảnh; ảnh gửi phím của agent (`image_key`: Claude Windows `ESC v`, Codex `^V`) |
| `clip.rs::right_click` | copy link dưới con trỏ, phát `TermEvent::LinkCopied` |
| `clip.rs::wheel_bytes` | mouse mode: báo cáo chuột; alt screen: phím mũi tên; còn lại cuộn scrollback |
| `clip.rs::take_clipboard` | OSC 52 (chỉ ghi, chỉ pane đang focus) |
| `features/workspace/pane_agent.rs::probe` | pane đang chạy agent nào (tab agent, shell có agent bên trong theo pid, session gắn vào) |

| `term/mouse.rs::mouse_bytes`, `report_down` / `report_move` / `report_up` | chương trình bật mouse mode (vim, htop, lazygit) nhận click, kéo, nhả chuột trái (SGR hoặc X10); giữ Shift thì chọn chữ như thường; Ctrl + click link vẫn mở link trước |
| `clip.rs::clip_key` (Insert) | Ctrl + Insert copy, Shift + Insert paste |

Bất biến: ConPTY coi `ESC CR` là gửi, nên xuống dòng phải là LF; shell thường giữ CR. Test: `tests/term_clip.rs`.
- Newline (`clip.rs::program_takes_paste`): pane shell gõ `claude` tay cũng nhận LF, nhờ marks `running` + bracketed paste đang bật.
- Font (`ui/fonts.rs::needed`): không nạp `Cascadia Mono` / Noto Symbols kèm app nếu Windows đã có cùng tên. gpui map font fallback theo tên họ, trùng tên thì số glyph của bản này bị vẽ bằng bản kia (`❯` 762 thành `┙`).
- `term/pane_input.rs::prompt`: gate theo `ScreenAsk` (chỉ `Clear`), paste theo khối 4000 byte, chờ `SUBMIT_DELAY_MS`, còn `Menu` thì không Enter.
- Thứ tự khoá: luôn `model` rồi mới `prompt` (read thread `feed_model`); `cmd_gate.rs::command_facts` lấy mode trước, khoá `prompt` trong block riêng.
- Replay khi attach (`hub.rs::sink`): chunk `Data` đầu tiên sau `Ready { replay: true }` là ring, đi `TermFeed::replay` (chỉ vẽ, bỏ `take_events`), không trả lời DSR / DA / OSC 10, 11 cũ, không chép OSC 52 cũ. Ring rỗng thì chunk live đầu bị coi là replay (core-pty không gửi frame rỗng).
- `hub.rs::HubPane`: `Drop` gọi `close` đúng 1 lần (`first_close`), pane `kills_on_close` thì kill, attach thì detach; view drop trước khi `host.open` xong cũng không rò process.
- Kéo thả tệp: `features/workspace/pane_drop.rs::file_drop` gắn `on_drop::<ExternalPaths>` vào từng group có terminal, focus group rồi dán; `plan` / `quote_path` ở `term/drop_paths.rs` (clip.rs dùng chung), `app/root_drop.rs` re-export và giữ làm dự phòng.
- `mouse.rs::watch_drag`: đang chọn chữ / báo chuột thì nghe `MouseMoveEvent` toàn cửa sổ khi chuột ra ngoài pane; `report_move` mất mouse up (Alt + Tab) thì gửi release; `report_allowed`: đang cuộn lịch sử ở màn thường thì không gửi report mới.
- `input.rs::mouse_up` trả sớm khi không chọn / không báo chuột; preedit IME cuộn về đáy trước `set_marked`.
- Nhận diện agent theo pid (`pane_agent.rs::probe`, `cmd_history.rs::agent_inside`): core chỉ gán `provider` cho Codex, thiếu `provider` = Claude; đừng lọc `provider.is_some()`. `cmd.exe` không có mark OSC 633 nên chỉ dựa vào đường pid này.
- Kéo từ cây Files: hàng cây phát `kit::DraggedPath` (`features/files/render.rs`), `pane_drop.rs::drop_path_on` nhận: pane agent thì dán `@đường-dẫn` tương đối cwd của agent (`term/drop_paths.rs::mention`, ngoài cwd thì tuyệt đối, có khoảng trắng thì `@"..."`), shell thường thì dán đường dẫn. Agent gõ tay trong shell lấy cwd theo pid, không theo cwd của tab. Test `tests/files_drag_pane.rs`.
