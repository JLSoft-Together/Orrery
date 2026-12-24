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

Bất biến: ConPTY coi `ESC CR` là gửi, nên xuống dòng phải là LF; shell thường giữ CR. Test: `tests/term_clip.rs`.
