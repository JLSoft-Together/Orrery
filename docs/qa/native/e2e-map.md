# Bảng chuyển E2E CDP sang native (WP-09.11)

Nguồn: SPEC-09 mục 4.8, 8.4. Bảng 1 là danh sách cố định các script E2E CDP của bản Tauri 4.1 (thư mục script đã xoá cùng vỏ Tauri ngày 18/12/2026, còn trong lịch sử git); `node scripts/e2e-coverage.mjs` lấy bảng 1 làm danh sách script cũ. Số dòng: 130 (129 script test + `cdp.cjs` helper; `v91-themes` trong SPEC-09 mục 1.3 không có file).

Quyết định: **Giữ** = viết lại trên bridge, cùng ý; **Mới** = viết lại có đổi vì UI đổi; **Bỏ** = không còn trên native; **Helper** = không phải kịch bản, có thay thế riêng. Cột "Kịch bản mới" là `meta.id` trong `apps/e2e-native/scenarios/<nhóm>/`, khớp tên `E:<tên>` ở cột "Kiểm bằng" của SPEC-08a, 08b (có `*` là glob). Tên chưa có file là treo; `e2e-coverage.mjs --strict` fail khi còn treo, dùng ở cổng của nhóm đó.

Tổng: Bỏ 6, Giữ 118, Mới 3, Helper 3.

## 1. Bảng script cũ

| Script cũ | Nhóm | Quyết định | Kịch bản mới | Cổng | Ghi chú |
|---|---|---|---|---|---|
| `csp` | Khung | Bỏ | - | G3 | CSP không còn trên native |
| `desktop-only` | Khung | Bỏ | `shell-single-instance` | G3 | thay bằng test khoá single instance |
| `prefs` | Khung | Giữ | `settings-backup` | G10 | restore backup prefs qua host |
| `v110-external-open` | Khung | Giữ | `shell-links` | G3 | deep link agent-monitor:// |
| `v111q-launch-argv` | Khung | Giữ | `shell-launch-argv` | G3 | - |
| `v112b-first-run` | Khung | Giữ | `shell-first-run` | G3 | - |
| `v112c-empty` | Khung | Giữ | `shell-empty-state` | G3 | - |
| `v25` | Khung | Mới | `onboarding-tour`, `shortcuts-dialog`, `attach-tray` | G4, G8 | bỏ phần classic và map context menu (Office, Map bỏ theo C1); "+" kiểu browser, guide, tip phím, attachments |
| `v27` | Khung | Giữ | `onboarding-quick-setup`, `settings-font` | G3, G10 | first run checklist, font code / giao diện, zoom |
| `v90-bug-report` | Khung | Giữ | `settings-bug-report` | G10 | - |
| `whats-new` | Khung | Giữ | `update-whats-new` | G3 | - |
| `window-restore` | Khung | Giữ | `shell-window-restore` | G3 | - |
| `v109-themes-all` | Theme | Mới | `theme-switch-all` | G3 | 22 theme thực, đọc màu node qua bridge |
| `rail` | Monitor | Giữ | `rail-basic` | G4 | - |
| `rail-peek` | Monitor | Giữ | `rail-peek` | G4 | - |
| `rail-reorder` | Monitor | Giữ | `rail-reorder` | G4 | - |
| `v102-next` | Monitor | Giữ | `monitor-compact` | G4 | bản next |
| `v103-polish` | Monitor | Giữ | `monitor-card`, `header-quota` | G4 | menu more đóng khi click ngoài / Esc / mất focus |
| `v103-rail` | Monitor | Giữ | `rail-collapse` | G4 | - |
| `v104-clash` | Monitor | Giữ | `monitor-clash` | G4 | - |
| `v104-inbox` | Monitor | Giữ | `inbox-basic`, `inbox-chip`, `inbox-answer` | G4 | - |
| `v109-notify` | Monitor | Giữ | `notify-basic` | G4 | - |
| `v109-project-menu` | Monitor | Giữ | `rail-project-menu` | G4 | - |
| `v109-share-mode` | Monitor | Giữ | `share-mode` | G4 | chuyển từ G8 (SPEC-08a Q4-8) |
| `v111-rail-filter` | Monitor | Giữ | `rail-filter-segment`, `monitor-rail-filter` | G4 | - |
| `v50-groups` | Monitor | Giữ | `monitor-groups` | G4 | - |
| `v52-polish` | Monitor | Giữ | `monitor-note`, `monitor-rename` | G4 | - |
| `v80-toasts` | Monitor | Giữ | `toast-basic` | G4 | - |
| `v89-pane` | Monitor | Giữ | `monitor-card` | G4 | - |
| `v89-session-tools` | Monitor | Giữ | `dialog-session-tools` | G4 | - |
| `wp112e-notify` | Monitor | Giữ | `notify-reminders` | G4 | - |
| `v100-menu-bar` | Menu click | Giữ | `menu-bar` | G4, G5 | ngoại lệ 6 |
| `v100-menu-click` | Menu click | Giữ | `menu-click` | G4, G5 | ngoại lệ 6 |
| `v100-menu-queue` | Menu click | Giữ | `menu-queue` | G4, G5 | ngoại lệ 6 |
| `v100-menu-toast` | Menu click | Giữ | `menu-toast` | G4, G5 | ngoại lệ 6 |
| `v109-footer-sys` | Header, footer | Giữ | `footer-sys` | G4 | - |
| `v109-shell-done` | Header, footer | Giữ | `shell-done` | G4 | - |
| `v112-header` | Header, footer | Giữ | `header-quota` | G4 | - |
| `p2` | Workspace | Giữ | `term-pty`, `workspace-restore` | G5 | launch picker, shell pane gõ, pane đứt socket nối lại |
| `p3` | Workspace | Giữ | `workspace-split`, `workspace-shortcuts` | G5 | Alt+Shift+D, Alt+Left, divider, reload giữ layout |
| `p4` | Workspace | Giữ | `git-worktree` | G5, G7 | branch label, worktree list / create / remove guards |
| `p5` | Workspace | Giữ | `workspace-restore`, `agent-resume-open` | G5 | restore sau restart, resume arg, cảnh báo 2 writer |
| `p6` | Workspace | Giữ | `workspace-close`, `inbox-chip` | G5 | sidebar nhóm, attention latch, xác nhận đóng |
| `pane-drag` | Workspace | Giữ | `workspace-pane-drag` | G5 | - |
| `project-panes` | Workspace | Giữ | `workspace-project-panes` | G5 | - |
| `shell-agent` | Workspace | Giữ | `workspace-agent-choice` | G5 | claude / codex gõ tay trong shell, header + icon + rail |
| `split` | Workspace | Giữ | `workspace-split` | G5 | - |
| `tabs-cwd` | Workspace | Giữ | `workspace-tabs-cwd` | G5 | - |
| `tier2` | Workspace | Giữ | `workspace-layouts`, `workspace-layout-menu` | G5 | sidebar rows, layout project, script menu; phần classic bỏ |
| `v109-shortcuts` | Workspace | Giữ | `workspace-shortcuts`, `shortcuts-rebind` | G5 | - |
| `v111q-overview` | Workspace | Giữ | `workspace-overview` | G5 | - |
| `v112-cmdhist` | Workspace | Giữ | `workspace-cmdhist` | G5 | - |
| `v112d-launch-template` | Workspace | Giữ | `workspace-launch-template` | G5 | - |
| `v114-prompts` | Workspace | Giữ | `prompts-editor` | G5 | - |
| `v118-stage` | Workspace | Giữ | `workspace-stage` | G5 | - |
| `v77b` | Workspace | Giữ | `workspace-restore`, `prompts-editor` | G5 | prompt samples, restore cwd sau restart |
| `v78` | Workspace | Giữ | `palette-open`, `palette-scope-project` | G5, G8 | Go to project Ctrl+Alt+P |
| `core-pty` | Terminal | Giữ | `term-pty` | G5 | - |
| `term-ime` | Terminal | Giữ | `term-ime` | G5 | ime.replay tự động; IME thật QA tay G0, G5, G12 |
| `v109-term-search` | Terminal | Giữ | `term-search` | G5 | - |
| `drawable-preview` | Files | Giữ | `drawable-*` | G9 | port native C3 |
| `explorer` | Files | Giữ | `files-explorer-tree` | G6 | - |
| `explorer-menu` | Files | Giữ | `files-explorer-menu` | G6 | - |
| `file-editor` | Files | Giữ | `files-editor-save`, `files-editor-autosave` | G6 | editor TextKit 2 ở mac |
| `links` | Files | Giữ | `files-links` | G6 | - |
| `minimap` | Files | Giữ | `files-minimap` | G6 | - |
| `v103-explorer` | Files | Giữ | `files-explorer-views` | G6 | - |
| `v111-send-selection` | Files | Giữ | `files-send-selection` | G6 | - |
| `v67-ide` | Files | Giữ | `files-nav`, `files-outline` | G6 | - |
| `v69-ide` | Files | Giữ | `files-search-replace`, `files-quick-open` | G6 | - |
| `browser` | Browser, preview | Giữ | `webview-browser` | G3 | giữ webview lâu dài |
| `flutter-preview` | Browser, preview | Giữ | `flutter-preview`, `flutter-states` | G9 | port native C3 |
| `layout-speed` | Browser, preview | Giữ | `layout-states` | G9 | port native C3 |
| `loose-kit` | Browser, preview | Giữ | `layout-pick` | G9 | layout XML ngoài project render bằng kit gói sẵn |
| `t1` | Browser, preview | Giữ | `webview-browser` | G3 | child webview: executeJavaScript, getURL, page-title-updated |
| `v111-pick` | Browser, preview | Giữ | `webview-pick` | G3 | giữ webview lâu dài |
| `v111-preview` | Browser, preview | Giữ | `webview-preview` | G9 | - |
| `diff` | Git | Giữ | `git-diff` | G7 | - |
| `github-accounts` | Git | Giữ | `git-accounts` | G7, G8 | - |
| `log` | Git | Giữ | `git-log` | G7 | - |
| `split-diff` | Git | Giữ | `git-split-diff` | G7 | chỉ chạy classic hôm nay, viết cho next |
| `v103-log-diff` | Git | Giữ | `git-log-diff` | G7 | - |
| `v104-turn-changes` | Git | Giữ | `turn-changes` | G7, G8 | - |
| `v109-diff-comments` | Git | Giữ | `diff-comments` | G7, G8 | - |
| `v109-secret-guard` | Git | Giữ | `secret-guard` | G7, G8 | - |
| `v111-checklist` | Git | Giữ | `git-checklist` | G7 | - |
| `v111-pr` | Git | Giữ | `git-pr` | G7, G8 | - |
| `v111-wt` | Git | Giữ | `git-worktree` | G7 | - |
| `v112-stash` | Git | Giữ | `git-stash` | G7 | - |
| `agent-api` | Agent tools | Giữ | `mcp-workspace`, `mcp-who-is-editing` | G3, G8 | - |
| `extensions` | Agent tools | Giữ | `extensions-view`, `extensions-card` | G8 | chỉ chạy classic hôm nay |
| `v104-deepseek-lazy` | Agent tools | Giữ | `deepseek-hand-back` | G8 | - |
| `v109-chat-view` | Agent tools | Giữ | `chat-view`, `chat-fold` | G8 | - |
| `v111-commit-chat` | Agent tools | Giữ | `chat-commit` | G8 | - |
| `v111-export` | Agent tools | Giữ | `chat-export` | G8 | - |
| `v49-open` | Agent tools | Giữ | `mcp-open-session` | G3 | env ORRERY_API / TOKEN / MCP_CONFIG của pane, không CCM_* |
| `v51-compact` | Agent tools | Giữ | `agent-compact-menu`, `agent-ctx-compact` | G8 | ngoại lệ 1 |
| `v70-tools` | Agent tools | Giữ | `agent-turn-card`, `dialog-session-tools` | G8 | chỉ chạy classic hôm nay |
| `v72` | Agent tools | Giữ | `dialog-perm-advisor`, `run-crash` | G8, G9 | background context, permission advisor, Run crash chip |
| `v73` | Agent tools | Giữ | `history-tool-stats`, `usage-limits` | G8, G11 | tool stats, usage-limit chip trên pane agent |
| `v76` | Agent tools | Giữ | `dialog-resources`, `resources-port-bar` | G8 | Resources card, port conflict, keep-awake |
| `v80-mcp` | Agent tools | Giữ | `mcp-open-session`, `mcp-tools-matrix` | G3, G8 | ngoại lệ 5 |
| `devices` | Run, Devices | Giữ | `devices-view`, `devices-row` | G9 | - |
| `run-pane` | Run, Devices | Giữ | `run-pane`, `run-bar` | G9 | - |
| `v97-device` | Run, Devices | Giữ | `dialog-device-ui-test`, `devices-pair` | G9 | - |
| `push` | Remote | Giữ | `remote-push` | G10 | chỉ classic hôm nay, viết cho next |
| `v113-connect` | Remote | Giữ | `remote-link`, `remote-pair-panel` | G10 | - |
| `v97-remote` | Remote | Giữ | `remote-pair`, `remote-wizard` | G4, G10 | - |
| `v98-remote-next` | Remote | Giữ | `remote-settings`, `remote-push-setup` | G10 | - |
| `v101-apps-ram` | Disk | Giữ | `disk-ram`, `disk-apps` | G11 | - |
| `v101-diskclean` | Disk | Giữ | `disk-clean`, `disk-clean-onetap` | G11 | - |
| `v101-diskclean-system` | Disk | Giữ | `disk-clean-group` | G11 | - |
| `v101-diskmap-fast` | Disk | Giữ | `disk-treemap-data` | G11 | treemap port native C9 |
| `v101-diskmap-host` | Disk | Giữ | `disk-scan` | G11 | - |
| `v101-diskmap-ui` | Disk | Giữ | `disk-treemap-click`, `disk-view-switch` | G11 | treemap port native C9 |
| `v101-dupes` | Disk | Giữ | `disk-dupes` | G11 | - |
| `v101-mcp-disk` | Disk | Giữ | `mcp-workspace` | G11 | disk_search, disk_usage, disk_propose_delete |
| `v101-organize` | Disk | Giữ | `disk-organize` | G11 | - |
| `v101-projsize` | Disk | Giữ | `disk-project-size` | G11 | - |
| `v101-qa` | Disk | Giữ | `disk-nav`, `disk-select` | G11 | - |
| `v101-sdk-move` | Disk | Giữ | `disk-move` | G11 | - |
| `v101-snap` | Disk | Giữ | `disk-history` | G11 | - |
| `agent-map` | Office, Map | Bỏ | - | G3 | Office, Map bỏ theo C1 |
| `v79-shots` | Office, Map | Bỏ | - | G3 | ảnh minh hoạ, cảnh Office / Map bỏ theo C1 |
| `v80-shots` | Office, Map | Bỏ | - | G3 | ảnh minh hoạ, cảnh Office / Map bỏ theo C1 |
| `readme-shots` | Ảnh minh hoạ | Mới | `readme-shots` | G12 | chụp bằng screenshot, chạy tay |
| `run` | Runner | Bỏ | - | G3 | runner CDP cũ: thay bằng apps/e2e-native/run.mjs (CLASSIC_ONLY bỏ) |
| `cdp` | Helper | Helper | - | G3 | thay bằng apps/e2e-native/adapters/tauri-cdp.mjs |
| `pane-probe` | Helper | Helper | - | G3 | hàm đọc env / call file của pane MCP, chuyển vào fixtures native |
| `ui-gen` | Helper | Helper | - | G3 | hàm sinh script đổi theme / motion cho web, không còn cần |

## 2. Kịch bản gộp

Một file kịch bản phủ nhiều tên `E:` của parity khi các tên đó cùng một luồng. `e2e-coverage.mjs` coi các tên ở cột "Phủ tên parity" là đã có file khi file ở cột "Kịch bản" tồn tại.

| Kịch bản | Phủ tên parity | Ghi chú |
|---|---|---|
| `settings-pages` | `settings-page`, `settings-locked` | 10 trang `settings-page-<id>`, trang khoá `settings-locked-open` |
| `settings-search` | `settings-search` | ô tìm, `set-hit-<i>`, Enter nhảy trang |
| `agent-palette` | `palette-open`, `palette-input`, `palette-empty` | `kit.input.palette`, `kit.row.palette.<pos>`, `kit.list.palette`, `kit.empty.palette` |
| `mcp-open-pane` | `mcp-open-session` | mở 2 pane shell bằng `open_session`, mỗi pane một id và một tab có nhãn; pane claude (stand-in): prompt mặc định không gửi, `submit: true` gửi đúng 1 lần, `resume` session đang chạy trả lại đúng pane đó |

## 3. Kịch bản khung (không ánh xạ parity)

Nhóm `smoke`, `sample`, `shots`, `shell` là kịch bản khung của WP-09.3, 09.7, 09.11; không cần dòng parity trỏ tới.

| Kịch bản | Nhóm | Việc kiểm |
|---|---|---|
| `shell-open-app` | shell | mở app trên sandbox, có cửa sổ, `vm counts` đọc được |
| `shell-tray` | shell | `status-item read`, `click`; tray / status item có mục |
| `shell-menu` | shell | `menu` mac duyệt menu bar; Windows `unsupported` thì skip |
| `shell-deep-link` | shell | `agent-monitor://` mở app, đưa cửa sổ lên |
| `shell-single-instance` | shell | lần mở thứ 2 chuyển về cửa sổ cũ, không sinh instance mới |

## 4. Kịch bản WP-09.11 phần 2 (đã có file)

Fixture local, không chạm app thật, không gửi tin Telegram thật: `apps/e2e-native/fixtures/telegram.mjs` (Bot API giả trên 127.0.0.1, cổng ngẫu nhiên), `phone.mjs` (client giao thức điện thoại, relay loopback), `mcp-matrix.mjs` (25 tool), `bridge.mjs` (skip mềm, `needPanes`, `firstToastId`). Lệnh bridge giả định (chưa có trong SPEC-09 mục 4.2, trả `unsupported` thì skip): `mcp {tool, args}`, `seed telegram {api, token, pairedChatId}`, `seed phone {role}` trả `{relayUrl, token}`, `seed workspace {waiting, panes, menu, addPane}`. Mac có thêm `seed agent {status}`, `seed telegram-route {project, chatId, threadId}`, `toast-reply {id, text, op}`; pane agent là `fixtures/fake-agent.mjs` đứng tên `claude` / `codex` đầu PATH sandbox.

| Kịch bản | Nhóm | Cổng | Việc kiểm | Ngoại lệ |
|---|---|---|---|---|
| `mcp-tools-matrix` | mcp | G3 | đủ 25 tool của `tools.json` (12 workspace + 13 Desk), mỗi tool có shape `{ok, tool}`, `evict` + `clock` thay chờ 10 phút | 5 |
| `remote-host-real` | remote | G3 | điện thoại giả ghép qua relay loopback: `hello`, `ws.snapshot` sau khi ẩn cửa sổ, `ws.patch` khi seed đổi, push 3 nhãn masked, `ws.menu` gõ đúng phím | 6, 7, 8 |
| `telegram-paired-submit` | telegram | G4 | tin tài khoản đã pair có mention bot vào pane project | 3 |
| `telegram-unpaired-ignored` | telegram | G4 | tài khoản lạ bị bỏ: pane không đổi, không có `sendMessage` tới tài khoản lạ | 3 |
| `telegram-send-button` | telegram | G4 | nút `telegram_send`: callback tài khoản lạ không gõ, callback đã pair gõ giá trị | 4 |
| `toast-reply` | toast | G4 | chưa gửi thì 0 byte; gửi thì chữ + Enter vào đúng pane | 10 |
| `toast-reply-closed` | toast | G4 | pane đã đóng: `accepted:false`, `reason:"pane-closed"`, pane khác không đổi | 10 |
| `toast-reply-nolog` | toast | G4 | chuỗi mồi không có trong `notify-log` và slice `vm` | 10 |

`scripts/qa-remote.mjs` viết lại: phần `rust` thêm `core-remote-proto`, 0 test khớp = FAIL, ratchet `scripts/qa-remote.min.json`, phần `host` chạy `remote-host-real` + `mcp-tools-matrix` khi có `--exe`, cờ `--selftest`, `--real-phone`, `--update-min`. Cột `applies_embed` đọc từ `docs/qa/native/e2e-baseline-4.1-{mac,win}.csv` (WP-09.0): `e2e-coverage.mjs` in số yes / no, cảnh báo lệch script.

## 5. Treo

- Còn treo (mac): `seed phone` và `seed workspace {menu}` chưa có nên `remote-host-real` còn skip (thiếu thêm client Noise cho điện thoại giả). Windows chưa có `seed agent`, `telegram-route`, `toast-reply`.

- Cột "Cổng" lấy theo SPEC-09 mục 4.8; dòng thêm từ việc đọc nội dung script (p2 đến p6, t1, tier2, v25, v27, v49-open, v72, v73, v76, v77b, v78, loose-kit, layout-speed, shell-agent, prefs, v103-polish) do WP-09.11 gán, chủ nhóm xác nhận khi viết kịch bản.
