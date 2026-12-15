# UI Orrery hiện tại (khảo sát 2026-12-15, để so với Orca)

- Desktop shell: `apps/web/src/features/next/components/NextShell.vue`. Rail trái có 3 mode (full / icon / overlay). Tab Workspace / Monitor nằm ở header rail. Footer rail có update pill, Telegram, phone chip, status popover, Usage, History, Activity, Settings, More. Đáy canvas có NextQuotaBar.
- Menu More: Extensions, Devices, Disk, Resources, Compact, Dim inactive, Thông báo, Phím tắt, Tour.
- Rail gom theo project / status / job (`LiveRail.vue`). Trạng thái pane: `rail/lib/railModel.ts:151-161`.
- Workspace có 2 mode stage / grid, stage 1 hoặc 2 pane (`workspace/lib/stage.ts`). Ctrl+K: `palette/components/CommandPalette.vue`.
- Settings có 11 trang và 6 alias cũ (`core/lib/uiTypes.ts:13-16`).
- Session: xterm là chính. Chat view (`features/chat/ChatView.vue`) bật bằng nút toggle (`useTermChat.ts`). Item: me, ai, tools, files (+/-), sys. Diff đầy đủ chỉ có ở ChangesPane.
- Đa máy: điện thoại có (`machines_state_page`, `multi_machine_providers`). Desktop không hiện máy khác.
- Điện thoại: Home danh sách máy, pair, monitor, chat_screen (chat), read_page (terminal), viewers git / file, pipeline, run, workspace / inbox.
- Native plan: token SPEC-04 §1.4 (radius 24 / 18 / 12 / 8; row 32; rail 264; motion 80 / 150 / 220 / 320). Phase P4 Monitor + rail, P5 Workspace, P6 Files, P7 Git, P8 Agent tools + chat, P9 Run + Devices, P10 Settings + Remote, P11 Disk / Usage / History.

## Pain point
- Chrome đông: rail header, footer 5 nút + chip, quota bar, menu More.
- Một việc có nhiều đường vào: thông báo (More + Settings); Telegram (footer + Settings + Integrations); Resources (More + status popover).
- Settings 11 trang cho 1 người dùng.
- 22 theme, 15 theme cũ chưa từng chạy trên next.
- Nhiều chế độ phải nhớ: rail 3 mode, 3 cách gom, stage / grid, 1 hoặc 2 pane.
- Chat và terminal tách nhau, phải bấm toggle.
- Điện thoại có đa máy, desktop thì không.
