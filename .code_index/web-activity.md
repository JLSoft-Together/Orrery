# web-activity

Panel "Hoạt động": timeline gộp sự kiện của mọi session (xong lượt, chờ bạn, lỗi, sửa N file, bắt đầu chạy).

## Đường vào

- Mở: `useActivityFeedStore().show(chip)`; Ctrl+K lệnh `c:activity` (`features/palette/components/CommandPalette.vue`); nút `ActivityButton` ở `features/workspace/components/WorkspaceFooter.vue`.
- Nạp dữ liệu: `app/stores/connection.ts::applyEvents` gom id terminal đổi + `activity` + `tool.span` của batch, cuối batch gọi `feed.observe` / `ingestActivity` / `ingestSpans`; `hydrate` gọi `feed.seed` (snapshot không sinh dòng).

## File chính

| File | Vai trò |
|---|---|
| `apps/web/src/features/activity/lib/feed.ts` | Logic thuần: `transitionKind`, `activityKind`, `mergeEdit`, `pushRow` (max `FEED_MAX` 500), `filterRows`, `groupByMinute`, `pinText` |
| `apps/web/src/features/activity/stores/feed.ts` | Store `useActivityFeedStore`: ring buffer `rows` (shallowRef), lọc chip / project / agent, `shown` giới hạn 80 dòng + `more()` |
| `apps/web/src/features/activity/components/ActivityDialog.vue` | Dialog lazy trong `App.vue`; bấm dòng = `useRevealInWorkspace().show` rồi `ui.focusTerminal`; ghim = `checklist(cwd, cwd, {op:'add'})` |
| `apps/web/src/features/activity/i18n/activity.ts` | Chuỗi en + vi, import tĩnh trong `apps/web/src/i18n/en.ts` và `vi.ts` |

## Bất biến

- Chỉ Observe: không polling, không event Rust mới; dòng chỉ mang project, agent, nhãn đã mask (`maskText`, cắt 120 ký tự), tên file (basename); không lưu prompt / title.
- Chờ bạn: dòng tạo khi status đổi sang `waiting`; `waitingFor` đến sau thì điền vào dòng đó (`relabelAsked`), không tạo dòng mới.
- Sửa file: span `access: 'edit'` đã đóng, không lỗi; gộp cùng terminal trong 60 giây thành 1 dòng (đếm path khác nhau).
- Lỗi: status `error` hoặc activity `*.failed`; cùng terminal trong 5 giây gộp 1 dòng.
- Bấm dòng: focus pane; nếu pane đang ở chat view thì cuộn xuống lượt mới nhất qua `core/lib/chatLive.ts` (`requestChatLive(paneKey)`, `ChatView` nghe). Giới hạn: không cuộn tới đúng lượt của dòng (protocol không mang số lượt), chỉ tới lượt mới nhất; pane ẩn thì cuộn khi hiện lại.
- Nút: footer `ActivityButton` (UI cũ) và `NextShell.vue` rail footer (UI next, badge `unseen` = "Chờ bạn" + lỗi chưa xem, reset khi mở panel).
- i18n namespace là `actFeed` (không dùng `activity`, trùng nhóm cũ trong en.ts).

## Liên kết

- Test: `lib/feed.test.ts`, `stores/feed.test.ts`, `apps/web/src/app/stores/connection.feed.test.ts`.
- Index kế: `web-core.md`, `features.md`.
