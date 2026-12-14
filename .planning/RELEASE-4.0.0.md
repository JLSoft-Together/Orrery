# Release 4.0.0 (2026-11-11)

Orrery 4 runs entirely on Rust (Tauri + `orrery-core`), no Electron, no Node. / Orrery 4 chạy hoàn toàn bằng Rust (Tauri + `orrery-core`), không còn Electron, Node.

## English

**New**
- Board tab: 4 columns (Needs you · Running · Idle · Done today), 1 card per session
- Orbit tab: sessions on priority rings, detail panel, focus view per session (Enter / Esc)
- Running commands panel: every running tool, full command (secrets masked), run time, open pane (key `)
- Alt+1 / Alt+2 switch Board / Orbit; agents shown by icon

**Lighter**
- Installer −84% (macOS 147 → 24 MB, Windows 147 → 19 MB), installed 325 → 54 MB
- RAM about −55%, CPU up to −72% (table below)
- UI stays smooth under load; no blur (less GPU)

**Heads-up**
- Settings, layouts, GitHub tokens carry over; Windows removes the old Electron app, data stays
- Telegram: sign in again once (Settings → Telegram) for topic scan and large files; the bot works without it
- Removed: Windows portable (use Setup), Linux builds
- Office (pixel-art room) is out for now, back later
- XML Layout Preview installs on demand (Settings → Integrations or the XML pane)

**Fixes**
- Shell servers named after the listening process (no more `cut` / `tee`)
- Exact subagent start time; macOS /tmp and /var paths

## Tiếng Việt

**Mới**
- Tab Bảng: 4 cột (Cần anh · Đang chạy · Rảnh · Xong hôm nay), mỗi session 1 thẻ
- Tab Quỹ đạo: session trên các vòng ưu tiên, panel chi tiết, màn tiêu điểm từng session (Enter / Esc)
- Panel Lệnh đang chạy: mọi tool đang chạy, lệnh đầy đủ (che secret), thời gian chạy, mở pane (phím `)
- Alt+1 / Alt+2 chuyển Bảng / Quỹ đạo; agent hiện bằng icon

**Nhẹ hơn**
- Bộ cài −84% (macOS 147 → 24 MB, Windows 147 → 19 MB), app đã cài 325 → 54 MB
- RAM giảm khoảng 55%, CPU giảm tới 72% (bảng dưới)
- UI mượt khi tải nặng; bỏ blur (đỡ GPU)

**Cần biết**
- Settings, layout, token GitHub được giữ; Windows tự gỡ bản Electron cũ, dữ liệu giữ nguyên
- Telegram: đăng nhập lại 1 lần (Settings → Telegram) để quét topic, gửi file lớn; bot vẫn chạy khi chưa đăng nhập
- Bỏ: bản Windows portable (dùng Setup), bản Linux
- Office (phòng pixel-art) tạm chưa có, bản sau có lại
- XML Layout Preview chỉ cài khi cần (Settings → Integrations hoặc pane XML)

**Sửa**
- Server chạy từ shell mang tên process đang listen (hết `cut` / `tee`)
- Giờ bắt đầu subagent chính xác; đường dẫn /tmp, /var trên macOS

## Speed / Tốc độ (MacBook Pro M5 24 GB, vs Electron + Node)

| | RAM | CPU |
|---|---|---|
| Idle / Không session | 651 → 291 MB | 0.6 → 0.3% |
| 6 × 3 subagents | 672 → 314 MB | 6.2 → 2.5% |
| 30 × 6 subagents | 755 → 308 MB | 19.0 → 5.4% |

First usage scan 4.29 GB: 3.1× faster / Quét usage lần đầu 4,29 GB: nhanh hơn 3,1 lần. CPU = % 1 core; RAM = RSS mọi process, gồm WebKit.
