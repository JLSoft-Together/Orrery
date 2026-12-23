## MAC-A4: Hoàn tác lấy file worktree, checkpoint so file đang sửa, ghi chú không đè
- Đọc: `HANDOFF-2026-12-23-1400-mac.md` mục 3c, `PROGRESS-2026-12-22-win-real.md` mục "Báo máy mac" (dòng W4c, W5, W6), `.code_index/win-compare.md`, mẫu `apps/win/src/features/compare` và hunks checkpoint, `apps/win/i18n`.
- Phạm vi: `apps/mac/Sources/{FeatureGit,FeatureAgentTools}` + test. Cấm: core, win, Feature khác.
- Tiêu chí:
  1. `ccm:wt-take` trả `undo`: hiện nút Hoàn tác, gọi `ccm:wt-take-undo`; nói rõ khi hoàn tác sẽ xoá file (`undoDeletes`); lỗi thử lại được; mã `skip-worktree`, `assume-unchanged` có câu riêng; core hỏi `takedelete` thì app không hỏi thêm.
  2. Checkpoint: `ccm:cp-file-diff` với `to:"worktree"`, giữ `hash`; `ccm:cp-revert-hunk` gửi `expectHash`; lỗi `changed` thì tải lại diff và báo.
  3. `ccm:notes-write` gửi `expectedMtime`; lỗi `conflict` giữ chữ user đang gõ, cho chọn tải bản mới hoặc ghi đè như Windows.
  4. Kết quả về muộn bị bỏ.
- Test: model cho từng đường lỗi + snapshot cho UI mới.
- Báo cáo: `.planning/wp/MAC-A4-report.md`
