# mac History tool không dùng (MAC-B15A)

- Feed lịch sử đã đủ từ HOST-HISTORY-WAKE (`TrustedTap` không lọc `TAP_ALLOWED`, `EntityParts.history`); treo cũ trong wp-status chỉ là ghi chú quá hạn.
- HIS-007 tool không dùng: ffi `history_unused_items(status_json, stats_json)` (core-vm `unused_items`), `HistoryCore.unusedItems`, `HistoryModel.requestExt` -> `ccm:ext-status` [null] (AppModel+AgentTools) -> `setExtStatus` -> `unused` (cache theo [status, toolStats]); `HistoryUnusedView.swift` `UnusedToolsPanel` (max 12 dòng, ẩn khi rỗng). Chưa có nút mở Extensions: mac chưa có trang Extensions.
