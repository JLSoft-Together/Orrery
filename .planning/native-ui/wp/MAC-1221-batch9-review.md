# MAC-1221 batch 9 review (commit 5ce8c50b)

Phạm vi: MAC-RESTORE, MAC-MCP-HEAD, MAC-FIX-B8. Chỉ đọc code, không build, không chạy app. Kết luận: không có lỗi chặn merge, 3 mục HIGH/MED đáng sửa trước khi tin tính năng "Nạp lại MCP".

Kiểm chung đạt: không có comment trong code mới (kể cả `///`), không có "·" / em dash trong chuỗi UI mới, i18n en + vi đủ cho `ws.mcp.*`, `restore.*`, `notify.group.waiting.one`, `AppModel.swift` 295 dòng (≤300, còn 5 dòng đệm), mọi file mới < 140 dòng, màu qua tone token, nhãn MCP có icon + chữ + tone waiting, Esc / Return qua `KitButton key: .cancel/.confirm`, restore không submit prompt (chỉ `openLayout`), layer-rules: `mcp_pane_facts` đã vào FACADE, `McpFacts` cùng 1 type (host-core dùng `core_vm::...::McpFacts`), `age as u64` từ f64 đã `.max(0.0)` nên không panic.

## HIGH

1. `apps/mac/Sources/FeatureWorkspace/Views/PaneHead.swift:149`: nút Nạp lại MCP chỉ khoá khi `status == .working`. Pane `waiting` (đang hỏi permission / câu hỏi), `idle` đang gõ dở, `unknown`, `stale` vẫn bấm được, kill pty ngay, không confirm. Mất câu hỏi đang chờ chủ nhân và input chưa gửi. Sửa: chỉ cho khi status thuộc `idle / done / stale / error`, thêm confirm (`ConfirmDialog` kiểu `closeTabs`) nêu "pane sẽ bị đóng và resume lại"; test thêm case waiting / unknown disabled.

2. `apps/mac/Sources/FeatureTerminal/TerminalRegistry.swift:192-198` + `HubTerminalView.swift:138`: `restart` gọi `terminate()` ép `spawned = true` nên `close()` luôn `pane.kill()`, kể cả pane `.attach` (pty do host / cửa sổ khác mở, hoặc view-only). Reload MCP có thể giết pty không phải của pane này. Sửa: chỉ cho `reloadMcp` khi view đang `spawned` thật (pane do hub này spawn); pane attach thì ẩn mục menu và không tính `mcpMissing` (xem mục 3).

## MED

3. `apps/core/crates/ffi-swift/src/mcp_ffi.rs:8-10` + `host-core/src/facade.rs:216-221`: pty không có entry trong registry trả `McpFacts::default()` (`has_token = false`) nên `mcp_missing_for` báo thiếu NGAY, không grace. Pane attach tới pty cũ / pty chưa kịp reserve (đúng lúc `onPaneReady` kích refresh) bị gắn nhãn sai. Sửa: pty không có entry thì trả `None` (không biết), hoặc Swift chỉ probe pane `spawned`; giữ `has_token = false` chỉ cho đã reserve nhưng thiếu token. Test `unknown_pty_flags_agent_presets_only` đang khoá hành vi sai này, đổi lại.

4. `apps/mac/Sources/Router/AppModel+Mcp.swift:43-51`: timer 5s chạy mãi, vi phạm "No high-frequency polling". Không dừng khi app ẩn / không có pane claude, codex (vẫn thức dậy 12 lần / phút, chỉ thoát sớm khi `items` rỗng). Cách dựa trên sự kiện: trạng thái `missing` chỉ phụ thuộc `called` và tuổi pane (grace `MCP_GRACE_MS` 30s). Dùng (a) `onPaneReady` (đã có), (b) 1 `Task.sleep(MCP_GRACE_MS + 1s)` một lần cho mỗi pane vừa ready, (c) kích refresh trong `pushCoreContexts` khi tập pane claude / codex đổi hoặc status đổi, có throttle ≥ 5s, (d) tốt nhất core phát event khi `called` đổi (registry `mcp_state`). Bỏ vòng `while`; nếu giữ tạm thì dừng khi `NSApplication.isHidden` / không có tab agent và nâng interval lên 30s.

5. `apps/mac/Sources/Router/AppModel+Mcp.swift:55-65` + `AppModel+Core.swift:31`: `refreshMcp` chạy song song (timer + `onPaneReady` Task không lưu), 2 kết quả về lệch thứ tự thì kết quả cũ ghi đè mới (`apply`). Sửa: tăng `epoch` trước khi probe, bỏ kết quả có epoch cũ; hoặc serial qua 1 Task duy nhất.

6. `apps/mac/Sources/Router/AppModel+Mcp.swift:73-79`: `reloadMcp` không có provider (session chưa lên `monitor`) thì `reopen` trả nil và im lặng không làm gì, nhãn vẫn còn. Resume dùng `SessionRef.id` (id monitor); với Codex id này phải là thread id mà `TermOpen::Agent.resume` mong đợi, report cũng ghi "cần kiểm tay". Sửa: nút hiện toast lỗi khi `reopen` nil; test round trip claude + codex bằng fixture; không bật cho codex tới khi kiểm xong.

7. `apps/mac/Sources/FeatureWorkspace/Model/RestoreStore.swift:28-36`: `note` ghi UserDefaults mỗi lần `groups` / `tree` đổi, không debounce. Kéo thanh chia split (nếu `tree` giữ ratio) ghi mỗi tick; `pushCoreContexts` còn chạy theo mọi frame monitor nên mỗi lần phải dựng `snapshot` + so sánh. Sửa: debounce 1-2s (1 `Task` huỷ và đặt lại, huỷ khi `finish`), `finish` luôn ghi cuối.

8. `apps/mac/Sources/FeatureWorkspace/Model/RestoreStore.swift:28`: layout rỗng không ghi đè (`paneCount > 0`). Chủ nhân đóng hết pane rồi thoát: lần sau vẫn đề nghị layout cũ đã chủ động đóng, và cờ clean vẫn set. Sửa: `finish` với layout rỗng thì xoá `lastKey` (chỉ ở đường thoát sạch, không ở lúc layout rỗng tạm thời khi đang khởi động).

9. `apps/mac/Sources/Router/AppModel+Start.swift:60`: guard mới `restoreMode != .off, ...` cũng chặn `layouts.startLayout` (layout do chủ nhân chọn làm start) khi mode off. Trước đây `restoreOnStart` mặc định true, nay đổi nghĩa. Sửa: `startLayout != nil` luôn chạy; chỉ nhánh `offerRestore` kiểm `restoreMode`.

10. `apps/mac/Sources/FeatureWorkspace/Views/RestorePickerDialog.swift:49-58`: `ListRow` không truyền `selected:` nên VoiceOver không biết project nào đang tick (checkbox chỉ là `KitIcon`, decorative). Sửa: `ListRow(..., selected: picker.isPicked(project.key))` (ListRow đã thêm trait `.isSelected`), hoặc `.accessibilityValue`; row `gone` nên `.disabled(true)`.

11. `apps/mac/Sources/FeatureNotify/Notifier.swift:94-96`: nhánh merge + waiting local dựng thông báo lẻ với `coalesced: 0`, bỏ `n` policy đã tính (đếm gộp). Nếu cùng session waiting nhiều lần trong cửa sổ thì mất số "x lần". Sửa: truyền `coalesced: n`; thêm test.

## LOW

12. `apps/mac/Sources/FeatureNotify/Notifier.swift:109-116`: `tail` là Task không huỷ khi `Notifier` bỏ; 1 `post` treo (UNUserNotificationCenter không trả) chặn toàn bộ thông báo sau (head-of-line, không deadlock vì không có vòng chờ). Sửa: `timeout` quanh `poster.post` (vd 5s) hoặc huỷ `tail` trong `deinit` / `stop`.

13. `apps/mac/Sources/Router/AppModel+Mcp.swift:13-14,26-29`: `generations` không dọn khi tab đóng (rò nhẹ theo số tab từng reload). Sửa: `McpWatch.forget(tabId)` gọi ở nơi `terminals.close`.

14. `apps/mac/Sources/Router/AppModel+Mcp.swift:44-46`: `guard let self` trong `while` giữ strong `AppModel` suốt `Task.sleep`; chỉ nhả khi `stopCore` huỷ. Bình thường ổn, nhưng test tạo AppModel mà không `stopCore` sẽ rò. Sửa: `weak` lại sau mỗi lần sleep (đã `guard` đầu vòng; thêm `self = nil` không được, dùng closure gọi `[weak self] in await self?.refreshMcp()`).

15. `apps/mac/Sources/Router/AppModel+Restore.swift:23-29`: `missingDirs` chỉ lọc tab shell; tab session có cwd đã mất vẫn `restore` (gắn lại nếu session còn sống, vô hại), nhưng picker đánh dấu cả project "thư mục không còn" nên chữ nút `Khôi phục N tab` đếm sai. Sửa: `runCount` trừ tab session của project gone, hoặc ghi rõ trong report.

16. `apps/core/crates/core-monitor/src/monitor/publish.rs` (hàm `main_provider`): so sánh `started_at` theo chuỗi, đúng chỉ khi mọi nguồn cùng định dạng ISO UTC `Z`. Codex ghi offset khác sẽ sai thứ tự. Sửa: parse sang epoch (`core_store::time`) trước khi so, thêm test offset `+07:00`. Nếu đã chắc 1 định dạng thì thôi.

## Trả lời các câu trọng tâm

- FIX-B8: reply của waiting local còn nguyên khi nhóm merge (post lẻ + nhóm chỉ `replacing` member done / remote); post tuần tự bằng chuỗi Task nên không deadlock; `main_provider` có 3 test (sớm nhất thắng, hoà / thiếu start theo id, codex-only + subagent), đủ cho logic, thiếu mục 16.
- RESTORE: ghi theo thay đổi layout, không timer, nhưng chưa debounce (mục 7); cờ clean ghi trong `AppModel.stop()`, `AppController.terminate` và `shouldTerminate` đều gọi; crash / kill thì không có cờ nên `unclean = true` đúng; auto mode bỏ tab shell của thư mục mất, không mở lại gì hỏng; dialog có Esc / Return, thiếu a11y selected (mục 10).
- MCP-HEAD: `ffi-swift` → `host_core::facade` → `core_vm::mcp_missing_for` đúng layer, không unwrap dữ liệu ngoài; `reloadMcp` chỉ chạy khi chủ nhân bấm, không gõ gì vào pane, nhưng khoá chưa đủ (mục 1, 2).
