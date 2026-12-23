# MAC-B3: phím Tab trong dialog, 3 test node đỏ

Model: sonnet. Cây: `/Users/jin/work/web/Orrery` (`master`). Báo cáo: `MAC-B3-report.md`.

1. Kịch bản `apps/e2e-native/scenarios/a11y/keyboard-only.e2e.mjs` lỗi trên app QA: mở dialog layouts (Cmd+Alt+L), bấm Tab thì không node nào `focused`; sau Esc cũng không. Tìm nguyên nhân thật:
   - App: dialog kit không đặt focus ban đầu / không nhận Tab (`OrreryUI` `FocusWrap`, `KitFocus`, `KeyReserving`, view dialog layouts), không trả focus về chỗ cũ khi đóng. Lưu ý macOS mặc định tắt Keyboard navigation nên `Button` SwiftUI không nhận Tab; app cần dùng được bằng bàn phím mà không phụ thuộc cài đặt đó.
   - Hoặc cầu: `E2EBridge/E2ETree.swift` (`axFocused`) không đọc được focus của SwiftUI.
   Lỗi app thì sửa app (ở kit, áp cho mọi dialog), lỗi cầu thì sửa cầu. Không nới assert. Kết luận kèm bằng chứng.
2. `cd apps/e2e-native && node --test`: 3 test đỏ có sẵn (`fixtures/mcp-matrix.test.mjs:20`, `lib/shots.test.mjs:50`, `:189`). Xem git log từng file, xác định test cũ hay code / dữ liệu sai, sửa đúng chỗ. Không xoá assert cho xanh. `:50` đòi `full.length <= 400`: tìm lý do giới hạn trước khi đổi số.

Phạm vi: `apps/mac/Sources/{OrreryUI,E2EBridge}`, view của dialog layouts, test đi kèm, `apps/e2e-native`. Cấm: `apps/win`, `apps/core`, `Router/`, `FeatureTerminal/`, `FeatureFiles/`, `Links/` (gói B2 đang sửa ở worktree khác).
Kiểm: test unit cho phần sửa, `OrreryUITests`, `OrreryUISnapshotTests` (baseline không được đổi ngoài ý muốn), test target đã đổi, 3 lint, e2e đủ bộ trên app QA build mới, `node --test` xanh.
