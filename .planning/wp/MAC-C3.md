# MAC-C3: cảnh báo agent và lệnh xong tới được user

Luật: `.planning/native-ui/mac-kit/rules.md`, nhưng làm trong worktree được giao, không đụng cây chính. Báo cáo `MAC-C3-report.md` trong worktree. Model: opus (nhiều luồng thông báo, dễ báo trùng hoặc mất).

Nền: core tạo toast loại `stuck`, `loop`, `context`, `limit` (`core-toast/src/toaster/{observe,extra}.rs`) nhưng app mac không hiện vì `toast.show` bị bỏ qua (`host-core/src/{toast,episodes}.rs`), tránh trùng với `FeatureNotify/Notifier.swift`. Công tắc liên quan đang ẩn: bảng cuối `.planning/native-ui/GAP-mac-round2.md`. Hành vi 4.1: `docs/features-history.md`, `.code_index/native-toasts.md`, `core-vm/src/settings/entries_data.rs`.

1. `stuck`, `loop`, `context`, `limit` hiện thành thông báo mac, mỗi đợt đúng 1 lần, theo công tắc loại, giờ yên lặng, snooze, và không báo khi pane đó đang ở trước mắt (theo quy tắc sẵn có). Bấm thì tới đúng session. Loại Notifier đã tự báo (waiting, done, ...) không được báo hai lần. Bật lại cột "app" của 4 loại trong Settings.
2. `shellDone` + `shellDoneSeconds`: lệnh shell chạy lâu hơn ngưỡng và xong khi user không nhìn pane đó thì báo tên lệnh (đã che secret, max 1 dòng), exit code, thời gian. Nguồn `FinishedCommandDto` (`ffi-swift/src/term.rs`), chữ có sẵn `core-toast/src/text.rs::shell_title`. `trusted == false` thì không báo.
3. `contextWarn`, `costWarn`, `budget`: chỉ nối khi core có số thật (`contextTokens`, giá trong FeatureUsage). Không có số tin cậy thì để ẩn và ghi lý do. Cấm tự ước lượng token hay tiền.
4. `agentShim`: `host-core/src/term_hub.rs` đang cố định `shim: Some(true)`; cho đọc theo pref `ccm.agentShim`, mặc định bật như cũ. Hiện lại công tắc, ghi rõ chỉ áp cho pane mở mới.

`fileIcons`, `dust`, `foldMerged`, `devPreviewAutoOpen` vẫn ẩn, không làm. Sửa core: chỉ thêm, Windows giữ hành vi cũ, ghi mục "Báo Windows". Không gửi gì tới agent, không gọi Claude.

Nghiệm thu: test cho mỗi loại gồm báo trùng, tắt công tắc, giờ yên lặng, mở app khi đợt đã có sẵn (không báo lại); `N6ShellTests` sửa đúng danh sách công tắc ẩn; test core + mac 0 lỗi.
