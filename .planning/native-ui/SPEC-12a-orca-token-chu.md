# SPEC-12a: token màu, đổ bóng, bo góc, chữ của Orca

Bản 1, 18/12/2026. Phần 1 và 2 của gói ORCA-SPEC15. File chính: `SPEC-12-orca-parity.md`. Số đo từng vùng: `SPEC-12b-orca-vung.md`.

Nguồn: `D:\work\ref\orca` commit `d58d4e16`. Viết tắt: `main.css` = `src/renderer/src/assets/main.css`, `terminal.css` = `src/renderer/src/assets/terminal.css`.

Cách tính: script tạm đọc `:root` và `.dark`, thay `var()`, tính `color-mix()` (srgb và oklab) và `oklch()` ra sRGB 8 bit, rồi ghi hex + alpha. Kiểm tay: `--tab-active` light = #dddddd, dark = #383838; `--chat-canvas` dark = #151515; `--app-canvas` dark = #101010 (khớp giá trị ghi trong comment của chính Orca).

Giới hạn: bảng màu Tailwind (`amber-500`, `blue-500`...) lấy từ bản 4.3.3 có sẵn trong repo này, Orca khai 4.3.5. Chưa đối chiếu 2 bản, gói 1 nên kiểm lại khi có Tailwind 4.3.5.

Đã giải 230 token. Bảng 1.1 có 169 token liên quan, 61 token bỏ ra ngoài vì thuộc phần không làm hoặc không được chép (cửa sổ bảo mật, media viewer, Discord, Jira, brand mark, board của Orca).

## 1. Token màu

### 1.1 Bảng đầy đủ

Cột "Khoá `ui-base`": tên có sẵn = dùng khoá đó; **THÊM** = chưa có khoá tương đương, xem 1.4. Giá trị `#rrggbb / n%` là màu + alpha, phải giữ alpha, không trộn sẵn vào nền.

| Token Orca | Light | Dark | Dòng light | Dòng dark | Khoá `ui-base` |
|---|---|---|---|---|---|
| `--shell-frame` | #f5f5f5 | #2a2a2a | main.css:311 | - | **THÊM** |
| `--background` | #ffffff | #0a0a0a | main.css:340 | main.css:545 | canvas |
| `--editor-surface` | #ffffff | #1e1e1e | main.css:341 | main.css:546 | **THÊM** |
| `--foreground` | #0a0a0a | #f0f0f0 | main.css:342 | main.css:547 | ink |
| `--chat-code-base` | #ffffff | #000000 / 0% | main.css:351 | main.css:556 | dùng lại / không cần |
| `--chat-inline-code-base` | #ffffff | #000000 / 0% | main.css:353 | main.css:558 | dùng lại / không cần |
| `--chat-composer-base` | #ffffff | #000000 / 0% | main.css:356 | main.css:561 | dùng lại / không cần |
| `--card` | #ffffff | #171717 | main.css:362 | main.css:565 | surface |
| `--card-foreground` | #0a0a0a | #f0f0f0 | main.css:363 | main.css:566 | dùng lại / không cần |
| `--popover` | #ffffff | #171717 | main.css:370 | main.css:571 | raised |
| `--popover-foreground` | #0a0a0a | #f0f0f0 | main.css:371 | main.css:572 | dùng lại / không cần |
| `--floating-surface` | #ffffff / 82% | #000000 / 72% | main.css:373 | main.css:573 | **THÊM** |
| `--dialog-surface` | #ffffff / 96% | #171717 / 96% | main.css:374 | main.css:574 | **THÊM** |
| `--panel-surface` | #ffffff | #1f1f23 | main.css:376 | main.css:575 | **THÊM** |
| `--floating-border-default` | #000000 / 14% | #ffffff / 14% | main.css:378 | main.css:576 | **THÊM** |
| `--panel-border-default` | #000000 / 22% | #ffffff / 22% | main.css:379 | main.css:577 | **THÊM** |
| `--menu-border-default` | #000000 / 7% | #ffffff / 9% | main.css:380 | main.css:578 | **THÊM** |
| `--menu-separator-default` | #000000 / 7% | #ffffff / 10% | main.css:381 | main.css:579 | **THÊM** |
| `--primary` | #171717 | #e5e5e5 | main.css:382 | main.css:580 | accent |
| `--primary-foreground` | #fafafa | #171717 | main.css:383 | main.css:581 | on-accent |
| `--secondary` | #f5f5f5 | #262626 | main.css:384 | main.css:582 | control |
| `--secondary-foreground` | #171717 | #f0f0f0 | main.css:385 | main.css:583 | dùng lại / không cần |
| `--muted` | #f5f5f5 | #262626 | main.css:386 | main.css:584 | dùng lại / không cần |
| `--muted-foreground` | #696969 | #acacac | main.css:387 | main.css:585 | ink-muted, ink-faint, idle, stale |
| `--accent` | #f5f5f5 | #404040 | main.css:389 | main.css:587 | **THÊM** |
| `--accent-foreground` | #171717 | #f0f0f0 | main.css:390 | main.css:588 | dùng lại / không cần |
| `--border` | #e5e5e5 | #ffffff / 7% | main.css:391 | main.css:589 | line |
| `--input` | #e5e5e5 | #ffffff / 15% | main.css:392 | main.css:590 | line-strong |
| `--ring` | #a1a1a1 | #737373 | main.css:393 | main.css:591 | focus (xem 1.3) |
| `--terminal-pane-locate` | #155dfc | #51a2ff | main.css:394 | main.css:592 | dùng lại / không cần |
| `--agent-question` | #f54900 | #ff6900 | main.css:397 | main.css:594 | **THÊM** |
| `--agent-working` | #f0b100 | #f0b100 | main.css:399 | - | **THÊM** |
| `--agent-working-text` | #bb4d00 | #fdc700 | main.css:401 | main.css:595 | working |
| `--agent-question-text` | #ca3500 | #ffb86a | main.css:403 | main.css:596 | waiting |
| `--unread` | #2b7fff | #51a2ff | main.css:408 | main.css:599 | peer (gần nghĩa) |
| `--unread-inverse` | #2b7fff | #2b7fff | main.css:410 | - | dùng lại / không cần |
| `--unread-bell` | #fe9a00 | #fe9a00 | main.css:412 | - | **THÊM** |
| `--chart-1` | #8ec5ff | #8ec5ff | main.css:419 | main.css:604 | cat-1 |
| `--chart-2` | #2b7fff | #2b7fff | main.css:420 | main.css:605 | cat-2 |
| `--chart-3` | #155dfc | #155dfc | main.css:421 | main.css:606 | cat-3 |
| `--chart-4` | #1447e6 | #1447e6 | main.css:422 | main.css:607 | cat-4 |
| `--chart-5` | #193cb8 | #193cb8 | main.css:423 | main.css:608 | cat-5 |
| `--worktree-sidebar` | #f5f5f5 | #2a2a2a | main.css:424 | main.css:610 | side |
| `--worktree-sidebar-foreground` | #0a0a0a | #f0f0f0 | main.css:425 | main.css:611 | dùng lại / không cần |
| `--worktree-sidebar-accent` | #eaeaea | #353535 | main.css:426 | main.css:612 | fill |
| `--worktree-sidebar-accent-foreground` | #171717 | #f0f0f0 | main.css:427 | main.css:613 | dùng lại / không cần |
| `--worktree-sidebar-border` | #e5e5e5 | #ffffff / 7% | main.css:428 | main.css:616 | **THÊM** |
| `--worktree-sidebar-section-divider` | #d4d4d8 | #ffffff / 14% | main.css:429 | main.css:617 | **THÊM** |
| `--worktree-sidebar-ring` | #a1a1a1 | #737373 | main.css:430 | main.css:618 | dùng lại / không cần |
| `--sidebar` | #fafafa | #171717 | main.css:438 | main.css:625 | **THÊM** |
| `--sidebar-foreground` | #0a0a0a | #f0f0f0 | main.css:439 | main.css:626 | dùng lại / không cần |
| `--sidebar-primary` | #171717 | #1447e6 | main.css:440 | main.css:627 | dùng lại / không cần |
| `--sidebar-primary-foreground` | #fafafa | #f0f0f0 | main.css:441 | main.css:628 | dùng lại / không cần |
| `--sidebar-accent` | #f5f5f5 | #262626 | main.css:442 | main.css:629 | dùng lại / không cần |
| `--sidebar-accent-foreground` | #171717 | #f0f0f0 | main.css:443 | main.css:630 | dùng lại / không cần |
| `--sidebar-border` | #e5e5e5 | #ffffff / 7% | main.css:444 | main.css:631 | dùng lại / không cần |
| `--sidebar-ring` | #a1a1a1 | #525252 | main.css:445 | main.css:632 | dùng lại / không cần |
| `--terminal-pane-title-on-dark-fg` | #ffffff / 49% | #ffffff / 49% | main.css:446 | main.css:633 | dùng lại / không cần |
| `--terminal-pane-title-on-dark-active-fg` | #ffffff / 58% | #ffffff / 58% | main.css:447 | main.css:634 | dùng lại / không cần |
| `--terminal-pane-title-on-dark-input-fg` | #ffffff / 70% | #ffffff / 70% | main.css:448 | main.css:635 | dùng lại / không cần |
| `--terminal-pane-title-on-dark-placeholder` | #ffffff / 28% | #ffffff / 28% | main.css:449 | main.css:636 | dùng lại / không cần |
| `--terminal-pane-title-on-dark-button-fg` | #ffffff / 50% | #ffffff / 50% | main.css:450 | main.css:637 | dùng lại / không cần |
| `--terminal-pane-title-on-dark-button-hover-fg` | #ffffff | #ffffff | main.css:451 | main.css:638 | dùng lại / không cần |
| `--terminal-pane-title-on-dark-input-bg` | #ffffff / 4% | #ffffff / 4% | main.css:452 | main.css:639 | dùng lại / không cần |
| `--terminal-pane-title-on-dark-separator` | #ffffff / 6% | #ffffff / 6% | main.css:453 | main.css:640 | dùng lại / không cần |
| `--terminal-pane-title-on-dark-border` | #ffffff / 8% | #ffffff / 8% | main.css:454 | main.css:641 | dùng lại / không cần |
| `--terminal-pane-title-on-dark-border-active` | #ffffff / 26% | #ffffff / 26% | main.css:455 | main.css:642 | dùng lại / không cần |
| `--terminal-pane-title-on-light-fg` | #18181b / 59% | #18181b / 59% | main.css:456 | main.css:643 | dùng lại / không cần |
| `--terminal-pane-title-on-light-active-fg` | #18181b / 60% | #18181b / 60% | main.css:457 | main.css:644 | dùng lại / không cần |
| `--terminal-pane-title-on-light-input-fg` | #18181b / 82% | #18181b / 82% | main.css:458 | main.css:645 | dùng lại / không cần |
| `--terminal-pane-title-on-light-placeholder` | #18181b / 34% | #18181b / 34% | main.css:459 | main.css:646 | dùng lại / không cần |
| `--terminal-pane-title-on-light-button-fg` | #18181b / 50% | #18181b / 50% | main.css:460 | main.css:647 | dùng lại / không cần |
| `--terminal-pane-title-on-light-button-hover-fg` | #18181b | #18181b | main.css:461 | main.css:648 | dùng lại / không cần |
| `--terminal-pane-title-on-light-input-bg` | #18181b / 5% | #18181b / 5% | main.css:462 | main.css:649 | dùng lại / không cần |
| `--terminal-pane-title-on-light-separator` | #18181b / 10% | #18181b / 10% | main.css:463 | main.css:650 | dùng lại / không cần |
| `--terminal-pane-title-on-light-border` | #18181b / 18% | #18181b / 18% | main.css:464 | main.css:651 | dùng lại / không cần |
| `--terminal-pane-title-on-light-border-active` | #18181b / 45% | #18181b / 45% | main.css:465 | main.css:652 | dùng lại / không cần |
| `--git-graph-ref` | #007acc | #3794ff | main.css:466 | main.css:653 | **THÊM** |
| `--git-graph-remote-ref` | #b66dff | #b66dff | main.css:467 | main.css:654 | **THÊM** |
| `--git-graph-base-ref` | #ea5c00 | #ea5c00 | main.css:468 | main.css:655 | **THÊM** |
| `--git-graph-lane-1` | #ffb000 | #ffb000 | main.css:469 | main.css:656 | **THÊM** |
| `--git-graph-lane-2` | #dc267f | #dc267f | main.css:470 | main.css:657 | **THÊM** |
| `--git-graph-lane-3` | #994f00 | #ce9178 | main.css:471 | main.css:658 | **THÊM** |
| `--git-graph-lane-4` | #40b0a6 | #40b0a6 | main.css:472 | main.css:659 | **THÊM** |
| `--git-graph-lane-5` | #b66dff | #b66dff | main.css:473 | main.css:660 | **THÊM** |
| `--markdown-search-match` | #facc15 | #facc15 | main.css:475 | main.css:662 | dùng lại / không cần |
| `--markdown-search-match-active` | #fb923c | #fb923c | main.css:476 | main.css:663 | dùng lại / không cần |
| `--split-divider` | #868690 | #71717a | main.css:478 | main.css:665 | **THÊM** |
| `--split-divider-hover` | #71717a | #a1a1aa | main.css:479 | main.css:666 | **THÊM** |
| `--tab-active-base` | #ffffff | #0a0a0a | main.css:487 | - | dùng lại / không cần |
| `--tab-active` | #dddddd | #383838 | main.css:488 | main.css:670 | tab-on-bg, fill-strong |
| `--app-canvas` | #fafafa | #101010 | main.css:494 | main.css:687 | **THÊM** |
| `--pane-header` | #ffffff | #0a0a0a | main.css:496 | - | **THÊM** |
| `--toolbar-field` | #ebebeb | #262626 | main.css:498 | main.css:688 | **THÊM** |
| `--tab-strip-divider` | #e5e5e5 | #ffffff / 16% | main.css:501 | main.css:678 | **THÊM** |
| `--strip-bg-unfocused-group` | #f5f5f5 | #0a0a0a | main.css:505 | main.css:680 | **THÊM** |
| `--pill-active-bg-unfocused-group` | #ececec | #181818 | main.css:506 | main.css:681 | **THÊM** |
| `--strip-border` | #0a0a0a / 8% | #f0f0f0 / 6% | main.css:511 | main.css:689 | **THÊM** |
| `--destructive` | #e40014 | #ff6568 | main.css:698 | main.css:740 | error |
| `--destructive-foreground` | #ffffff | #450a0a | main.css:699 | main.css:742 | dùng lại / không cần |
| `--status-success` | #147638 | #86efac | main.css:700 | main.css:743 | done |
| `--status-success-background` | #147638 / 10% | #86efac / 10% | main.css:701 | main.css:744 | done-soft |
| `--status-success-border` | #147638 / 25% | #86efac / 25% | main.css:702 | main.css:745 | **THÊM** |
| `--status-warning` | #ca8a04 | #eab308 | main.css:704 | main.css:746 | dùng lại / không cần |
| `--status-warning-text` | #906406 | #eab308 | main.css:706 | main.css:747 | warning |
| `--status-warning-background` | #ca8a04 / 10% | #eab308 / 10% | main.css:710 | main.css:751 | warning-soft |
| `--status-warning-border` | #ca8a04 / 25% | #eab308 / 25% | main.css:711 | main.css:752 | **THÊM** |
| `--status-warning-foreground` | #906406 | #ecc54e | main.css:713 | main.css:754 | dùng lại / không cần |
| `--callout-note` | #0969da | #4493f8 | main.css:715 | main.css:755 | **THÊM** |
| `--theme-accent-foreground` | #fafafa | #171717 | main.css:717 | main.css:757 | dùng lại / không cần |
| `--callout-important` | #8250df | #ab7df8 | main.css:718 | main.css:758 | dùng lại / không cần |
| `--git-decoration-added` | #587c0c | #81b88b | main.css:719 | main.css:759 | diff-add |
| `--git-decoration-modified` | #895503 | #e2c08d | main.css:720 | main.css:760 | diff-mod |
| `--git-decoration-deleted` | #ad0707 | #c74e39 | main.css:721 | main.css:761 | diff-del |
| `--git-decoration-renamed` | #007acc | #73c991 | main.css:722 | main.css:762 | **THÊM** |
| `--git-decoration-untracked` | #007100 | #73c991 | main.css:723 | main.css:763 | **THÊM** |
| `--git-decoration-copied` | #007acc | #73c991 | main.css:724 | main.css:764 | dùng lại / không cần |
| `--git-decoration-ignored` | #737373 | #808080 | main.css:725 | main.css:765 | **THÊM** |
| `--diff-added` | #587c0c | #81b88b | main.css:726 | main.css:766 | dùng lại / không cần |
| `--diff-removed` | #ad0707 | #c74e39 | main.css:727 | main.css:767 | dùng lại / không cần |
| `--diff-added-background` | #587c0c / 13% | #81b88b / 16% | main.css:728 | main.css:768 | diff-add-soft |
| `--diff-added-gutter` | #587c0c / 26% | #81b88b / 30% | main.css:729 | main.css:769 | **THÊM** |
| `--diff-added-emphasis` | #587c0c / 15% | #81b88b / 20% | main.css:730 | main.css:770 | **THÊM** |
| `--diff-removed-background` | #ad0707 / 11% | #c74e39 / 18% | main.css:731 | main.css:771 | diff-del-soft |
| `--diff-removed-gutter` | #ad0707 / 22% | #c74e39 / 32% | main.css:732 | main.css:772 | **THÊM** |
| `--diff-removed-emphasis` | #ad0707 / 15% | #c74e39 / 20% | main.css:733 | main.css:773 | **THÊM** |
| `--notice-accent` | #f5f5f5 | #555555 | main.css:813 | main.css:839 | dùng lại / không cần |
| `--notice-accent-foreground` | #171717 | #f0f0f0 | main.css:814 | - | dùng lại / không cần |
| `--notice-edge` | #e5e5e5 | #ffffff / 7% | main.css:815 | - | dùng lại / không cần |
| `--notice-input` | #e5e5e5 | #ffffff / 15% | main.css:816 | - | dùng lại / không cần |
| `--notice-muted` | #f5f5f5 | #4a4a4a | main.css:817 | main.css:840 | dùng lại / không cần |
| `--notice-muted-foreground` | #696969 | #bcbcbc | main.css:818 | main.css:841 | dùng lại / không cần |
| `--notice-outline-edge` | #000000 / 0% | #000000 / 0% | main.css:819 | - | dùng lại / không cần |
| `--notice-secondary-edge` | #000000 / 0% | #000000 / 0% | main.css:820 | - | dùng lại / không cần |
| `--notice-surface` | #ffffff | #383838 | main.css:821 | main.css:834 | **THÊM** |
| `--notice-border` | #0a0a0a / 20% | #f0f0f0 / 22% | main.css:822 | main.css:835 | **THÊM** |
| `--notice-secondary` | #f0f0f0 | #4a4a4a | main.css:823 | main.css:836 | dùng lại / không cần |
| `--notice-description` | #0a0a0a / 80% | #f0f0f0 / 80% | main.css:825 | - | **THÊM** |
| `--chat-source-background` | #ffffff | #0a0a0a | main.css:1144 | main.css:1144 | dùng lại / không cần |
| `--chat-source-foreground` | #0a0a0a | #f0f0f0 | main.css:1145 | main.css:1145 | dùng lại / không cần |
| `--chat-source-muted-foreground` | #696969 | #acacac | main.css:1146 | main.css:1146 | dùng lại / không cần |
| `--chat-canvas` | #ffffff | #151515 | main.css:1148 | main.css:1148 | **THÊM** |
| `--chat-pane` | #ffffff | #151515 | main.css:1158 | main.css:1158 | **THÊM** |
| `--chat-sheet` | #ffffff | #1c1c1c | main.css:1160 | main.css:1160 | dùng lại / không cần |
| `--chat-foreground` | #272727 | #d6d6d6 | main.css:1164 | main.css:1164 | **THÊM** |
| `--chat-foreground-strong` | #0f0f0f | #ececec | main.css:1169 | main.css:1169 | **THÊM** |
| `--chat-sender` | #363636 | #c9c9c9 | main.css:1175 | main.css:1175 | dùng lại / không cần |
| `--chat-foreground-faint` | #696969 | #929292 | main.css:1180 | main.css:1180 | **THÊM** |
| `--chat-hint` | #939393 | #696969 | main.css:1189 | main.css:1189 | **THÊM** |
| `--chat-user-surface` | #f5f5f5 | #242424 | main.css:1194 | main.css:1194 | **THÊM** |
| `--chat-user-border` | #0a0a0a / 7% | #f0f0f0 / 6% | main.css:1198 | main.css:1198 | **THÊM** |
| `--chat-code-foreground` | #2f2f2f | #cfcfcf | main.css:1203 | main.css:1203 | dùng lại / không cần |
| `--chat-code-surface` | #fafafa | #f0f0f0 / 3.5% | main.css:1204 | main.css:1204 | **THÊM** |
| `--chat-code-border` | #0a0a0a / 7% | #f0f0f0 / 7% | main.css:1208 | main.css:1208 | **THÊM** |
| `--chat-inline-code-surface` | #f5f5f5 | #f0f0f0 / 6% | main.css:1209 | main.css:1209 | **THÊM** |
| `--chat-inline-code-border-color` | #0a0a0a / 9% | #f0f0f0 / 8% | main.css:1217 | main.css:1217 | dùng lại / không cần |
| `--chat-composer-surface` | #ffffff | #f0f0f0 / 4% | main.css:1225 | main.css:1225 | **THÊM** |
| `--chat-composer-border` | #0a0a0a / 11% | #f0f0f0 / 9% | main.css:1230 | main.css:1230 | **THÊM** |
| `--question-card-border` | #0a0a0a / 14% | #f0f0f0 / 16% | main.css:1236 | main.css:1236 | **THÊM** |
| `--question-option-border` | #0a0a0a / 16% | #f0f0f0 / 12% | main.css:1241 | main.css:1241 | **THÊM** |
| `--chat-focus-ring` | #858585 | #838383 | main.css:1247 | main.css:1247 | dùng lại / không cần |
| `--chat-warning` | #906406 | #ecc54e | main.css:1248 | main.css:1248 | dùng lại / không cần |
| `--chat-unread` | #094d9c | #78aff6 | main.css:1250 | main.css:1250 | dùng lại / không cần |
| `--chat-diff-added` | #415a0b | #a2c9a9 | main.css:1251 | main.css:1251 | **THÊM** |
| `--chat-diff-removed` | #7c0808 | #d37f70 | main.css:1252 | main.css:1252 | **THÊM** |
| `--chat-link` | #094d9c | #78aff6 | main.css:1253 | main.css:1253 | THÊM link |
| `--chat-selection-surface` | #b5d2f4 | #284770 | main.css:1259 | main.css:1259 | selection |
| `--orca-terminal-divider-color` | #d4d4d8 | #3f3f46 | terminal.css:31 | terminal.css:35 | **THÊM** |
| `--tab-decoration-deleted` | không khai | #db8c7e | - | main.css:675 | dùng lại / không cần |

### 1.2 Giá trị cho khoá `ui-base` đang có

Đây là phần gói 1 nhập thẳng. "Orca" = đúng token Orca, "suy ra" = Orca không có khoá này, giá trị do spec đề xuất từ token Orca.

| Khoá | Light | Dark | Nguồn |
|---|---|---|---|
| canvas | #ffffff | #0a0a0a | Orca `--background` |
| side | #f5f5f5 | #2a2a2a | Orca `--worktree-sidebar` = `--shell-frame` |
| surface | #ffffff | #171717 | Orca `--card` |
| raised | #ffffff | #171717 | Orca `--popover` |
| control | #f5f5f5 | #262626 | Orca `--secondary` |
| ink | #0a0a0a | #f0f0f0 | Orca `--foreground` |
| ink-muted, ink-faint | #696969 | #acacac | Orca `--muted-foreground` (Orca chỉ có 1 bậc chữ phụ) |
| line | #e5e5e5 | #ffffff / 7% | Orca `--border` |
| line-strong | #e5e5e5 | #ffffff / 15% | Orca `--input` |
| hover | #f5f5f5 | #404040 / 50% | Orca `ghost` hover, `ui/button.tsx:26-206` |
| fill | #eaeaea | #353535 | Orca `--worktree-sidebar-accent` |
| fill-strong | #dddddd | #383838 | Orca `--tab-active` |
| accent | #171717 | #e5e5e5 | Orca `--primary` |
| accent-ink | #0a0a0a | #f0f0f0 | suy ra: Orca không có chữ màu nhấn |
| on-accent | #fafafa | #171717 | Orca `--primary-foreground` |
| focus | #858585 | #838383 | Orca `--chat-focus-ring`; `--ring` là #a1a1a1 / #737373, xem 1.3 |
| selection | #b5d2f4 | #284770 | Orca `--chat-selection-surface` |
| working | #bb4d00 | #fdc700 | Orca `--agent-working-text` |
| waiting | #ca3500 | #ffb86a | Orca `--agent-question-text` |
| idle, stale | #696969 | #acacac | Orca `--muted-foreground` |
| done | #147638 | #86efac | Orca `--status-success` |
| error | #e30014 | #ff6568 | Orca `--destructive` #e40014, xem 1.3 |
| warning | #906406 | #eab308 | Orca `--status-warning-text` |
| working-soft | #f0b100 / 10% | #f0b100 / 10% | suy ra từ `--agent-working` |
| waiting-soft | #f54900 / 10% | #ff6900 / 10% | suy ra từ `--agent-question` |
| done-soft | #147638 / 10% | #86efac / 10% | Orca `--status-success-background` |
| error-soft | #e30014 / 4% | #ff6568 / 10% | suy ra, light hạ alpha còn 4% để đạt 4.5 (đo được 4.58; 10% chỉ được 4.08) |
| diff-add | #587b0c | #81b88b | Orca `--git-decoration-added` #587c0c, xem 1.3 |
| diff-del | #ad0707 | #d47767 | Orca `--git-decoration-deleted`, dark gốc #c74e39, xem 1.3 |
| diff-mod | #895503 | #e2c08d | Orca `--git-decoration-modified` |
| well | #ffffff | #282c34 | Orca theme terminal mặc định, mục 1.6 |
| well-ink | #2e3434 | #ffffff | như trên |
| well-selection | #accef7 | #5a7898 | như trên |

Các khoá `agent-*`, `model-*`, `cat-6..8`, `peer`, `favorite` là của Orrery: giữ giá trị theme `orrery` tương ứng, kiểm lại contrast trên nền mới. `bg-a/b/c`, `bg-image`: trong suốt, không gradient.

### 1.3 Chỗ giá trị Orca không qua test contrast của Orrery

`ui-base/src/theme/contrast.rs:18-32` đòi chữ ≥ 4.5 trên `canvas`, `side`, `surface`, `raised`. Đo bằng công thức WCAG:

| Token | Tệ nhất | Đạt 4.5 | Đề xuất |
|---|---|---|---|
| error light #e40014 | 4.47 trên side | lệch 0.03 | #e30014, mắt không thấy khác |
| diff-add light #587c0c | 4.48 trên side | lệch 0.02 | #587b0c |
| diff-add light trên diff-add-soft 13% | 4.13 | không | chữ trên nền soft dùng `ink`; hoặc hạ nền soft của khoá này, giữ 13% ở khoá diff riêng |
| diff-del dark #c74e39 | 3.13 trên side, 4.32 trên canvas | không | chữ dùng #d47767 (trộn 23% trắng); nền và gutter diff vẫn dùng #c74e39 gốc |
| ANSI dark 1 #cc6666, 9 #d54e53 | 3.77, 3.36 trên #282c34 | không | xem 1.6 |
| ANSI light 2, 3, 9, 13 | 3.53, 4.39, 4.18, 3.29 | không | xem 1.6 |
| chữ muted #696969 trên tab chọn #dddddd | 4.04 | không | tab đang chọn luôn dùng `ink` (Orca cũng vậy) |
| ring light #a1a1a1 | 2.58 trên trắng | viền focus cần ≥ 3 | dùng #858585 của `--chat-focus-ring` cho viền focus, giữ #a1a1a1 cho quầng 50% |
| agent-question light #f54900 | 3.30 trên side | đủ 3.0 cho icon | chỉ tô icon; chữ dùng `waiting` |
| agent-working #f0b100 light | 1.75 trên side | không | không tô icon bằng màu này; Orca tự dùng `--agent-working-text` cho vòng quay |
| emerald-500 #00bc7d light (done chưa đọc) | 2.27 trên side | không | dùng `done` #147638 |

Nguyên tắc: lệch ≤ 1 đơn vị màu thì chỉnh thẳng; lệch nhiều thì tách khoá chữ và khoá nền. Không hạ ngưỡng test.

### 1.4 Khoá cần thêm

`--shell-frame` và các alias trùng giá trị không cần khoá riêng. 64 dòng **THÊM** ở 1.1 gom lại còn các khoá sau:

| Nhóm | Khoá mới | Light | Dark |
|---|---|---|---|
| Khung | `editor-surface` | #ffffff | #1e1e1e |
| Khung | `app-canvas` (nền sidebar phải) | #fafafa | #101010 |
| Khung | `side-right` (`--sidebar`) | #fafafa | #171717 |
| Khung | `toolbar-field` | #ebebeb | #262626 |
| Khung | `side-divider` (`--worktree-sidebar-section-divider`) | #d4d4d8 | #ffffff / 14% |
| Tab | `tab-divider` | #e5e5e5 | #ffffff / 16% |
| Tab | `tab-active-unfocused` | #ececec | #181818 |
| Tab | `tab-hover` (pill hover) | #0a0a0a / 5% | #f0f0f0 / 6% |
| Seam | `seam`, `seam-hover` | #868690, #71717a | #71717a, #a1a1aa |
| Seam | `term-divider` | #d4d4d8 | #3f3f46 |
| Lớp nổi | `floating-line` | #000000 / 14% | #ffffff / 14% |
| Lớp nổi | `panel-line` | #000000 / 22% | #ffffff / 22% |
| Lớp nổi | `menu-line`, `menu-rule` | #000000 / 7%, 7% | #ffffff / 9%, 10% |
| Lớp nổi | `menu-hover` (`menu-item.ts:21-121`) | #000000 / 8% | #ffffff / 14% |
| Toast | `notice-bg`, `notice-line` | #ffffff, #0a0a0a / 20% | #383838, #f0f0f0 / 22% |
| Diff | `diff-add-gutter`, `diff-add-word` | 26%, 15% | 30%, 20% (của màu nền gốc) |
| Diff | `diff-del-gutter`, `diff-del-word` | 22%, 15% | 32%, 20% (của màu nền gốc) |
| Git | `git-renamed`, `git-untracked`, `git-ignored` | #007acc, #007100, #737373 | #73c991, #73c991, #808080 |
| Git | `graph-ref`, `graph-remote`, `graph-base` | #007acc, #b66dff, #ea5c00 | #3794ff, #b66dff, #ea5c00 |
| Git | `graph-1..5` | #ffb000 #dc267f #994f00 #40b0a6 #b66dff | #ffb000 #dc267f #ce9178 #40b0a6 #b66dff |
| Chat | `chat-bg`, `chat-ink`, `chat-strong`, `chat-faint` | #ffffff #272727 #0f0f0f #696969 | #151515 #d6d6d6 #ececec #929292 |
| Chat | `chat-user`, `chat-user-line` | #f5f5f5, 7% | #242424, 6% |
| Chat | `chat-code`, `chat-code-line` | #fafafa, 7% | #f0f0f0 / 3.5%, 7% |
| Chat | `composer`, `composer-line` | #ffffff, 11% | #f0f0f0 / 4%, 9% |
| Chung | `link` | #094d9c | #78aff6 |
| Chung | `unread` | #2b7fff | #51a2ff |
| Chung | `question`, `working-mark` (icon, vòng quay) | #f54900, #bb4d00 | #ff6900, #fdc700 |

Cách thêm ít rủi ro nhất: KHÔNG thêm vào `KEYS` của `scripts/lib/token-keys.mjs`, vì khoá ở đó bắt buộc cho mọi theme và kéo theo CSS của UI Vue. Thêm struct riêng trong `ui-base` (ví dụ `theme/extra.rs`): theme nào khai thì dùng giá trị khai, theme cũ suy ra từ khoá đang có (`seam` = `line-strong`, `menu-hover` = `hover`, `chat-bg` = `canvas`...). Nhờ vậy theme cũ không đổi màu.

### 1.5 Đổ bóng

| Lớp | Light | Dark | Nguồn |
|---|---|---|---|
| Menu | 0 1 2 đen 4%, 0 8 24 đen 8% | 0 12 32 đen 45% | `menu-surface.ts:3` |
| Popover, select, hover card | 0 16 36 đen 24%, viền trong 1px trắng 14% | 0 20 44 đen 42%, viền trong trắng 4% | `components/ui/popover.tsx`, `select.tsx` |
| Dialog | 0 20 60 đen 28%, viền trong trắng 8% | 0 24 72 đen 55%, viền trong trắng 6% | `components/ui/dialog.tsx` |
| Palette | 0 26 84 đen 32% | như light | `components/ui/command.tsx` |
| Toast | 0 16 40 -8 đen 28%, 0 3 8 đen 12% | 0 18 48 -8 đen 70%, 0 4 12 đen 35%, viền trong trên trắng 8% | `main.css:815-845` |
| Nổi chung | 0 10 24 đen 18% | như light | `main.css` `--shadow-floating` |
| shadow-xs, shadow-sm | 0 1 2 đen 5%; 0 1 3 đen 10% + 0 1 2 -1 đen 10% | như light | mặc định Tailwind |

`ShadowSpec` (`elevation.rs:18`) chỉ có 1 lớp, không có viền trong. GPUI `BoxShadow` có cờ `inset` (`ui/chrome.rs:29` đang đặt false). Gói 1 cần cho phép nhiều lớp.

Orca có `backdrop-blur` ở vài lớp nổi và làm mờ app 2px sau modal (`main.css:2221-2245`). Orrery không blur: dùng nền đặc, giá trị alpha của `--floating-surface`, `--dialog-surface` đổi thành đặc 100%.

### 1.6 Terminal

Nguồn `src/shared/terminal-themes/defaults.ts:6-56`.

| | Dark "Ghostty Default Style Dark" | Light "Builtin Tango Light" |
|---|---|---|
| nền, chữ | #282c34, #ffffff | #ffffff, #2e3434 |
| con trỏ | #ffffff | #2e3434 |
| chọn | #5a7898 | #accef7 |
| 0-7 | 1d1f21 cc6666 b5bd68 f0c674 81a2be b294bb 8abeb7 c5c8c6 | 2e3436 cc0000 4e9a06 8e7700 3465a4 75507b 05727e 6a6a6a |
| 8-15 | 666666 d54e53 b9ca4a e7c547 7aa6da c397d8 70c0b1 eaeaea | 555753 ef2929 1b7a1b 6d5a00 204a87 ad7fa8 034b50 3d3d3d |

Contrast tối thiểu lúc vẽ: Orca dùng 4.5 trên nền sáng, 3 trên nền tối (`terminal-contrast-correction.ts:5-6`). Orrery dùng 4.5 cho cả 2 (`term_palette/mod.rs:12`), nên đỏ trên nền tối sẽ sáng hơn Orca. Cần main quyết, xem SPEC-12 mục 6.

Test `contrast_report` đòi ANSI 1-6, 9-14 ≥ 4.5 trên `well`. Nhập màu gốc thì 6 ô không qua. Đề xuất: giữ màu gốc trong bảng, đổi test cho riêng 2 theme này sang kiểm màu SAU `minimum_contrast`, vì đó mới là màu người dùng thấy.

### 1.7 Màu cú pháp

Orca dùng theme gốc `vs` / `vs-dark` của Monaco (`use-monaco-theme.ts:50`), hex không nằm trong repo Orca: **CHƯA RÕ**. Đợt này giữ bảng `syn-*` của theme `orrery`, đi qua `readable_on` như hiện nay. Muốn khớp thật thì gói sau tải `monaco-editor` đúng phiên bản Orca khai, trích bảng rule, kèm giấy phép MIT của Monaco.

## 2. Bo góc, khoảng cách, chuyển động gốc

| Nhóm | Giá trị Orca | Orrery đang có |
|---|---|---|
| Bo góc | xs 2, `rounded` 4, sm 6, md 8, lg 10, xl 14, 2xl 18, full (`--radius` 10px, `main.css:42-240`) | tag 6, control 8, card 12, dialog 18 (`ui/tokens.rs:21-24`) |
| Map đề xuất | tag 6, control 8, menu 12, card 14, dialog 10, palette 14, toast 10 | cần thêm 3 bậc: menu, dialog riêng, palette |
| Bước khoảng cách | 4px, có nửa bước 2px | 2, 4, 6, 8, 10, 12, 14, 18, 24 (đủ, thiếu 16 và 20) |
| Thời lượng | mặc định 150ms | 80 / 150 / 220 / 320 |
| Easing mặc định | cubic-bezier(.4, 0, .2, 1); ease-out (0, 0, .2, 1); ease-in (.4, 0, 1, 1) | standard (.2, 0, 0, 1), enter (.22, 1, .36, 1), exit (.4, 0, 1, 1) |

Dialog của Orca bo 10, nhỏ hơn card 14. Đây là giá trị thật (`components/ui/dialog.tsx` dùng `rounded-lg`), không phải nhầm.

## 3. Chữ

### 3.1 Font

| Vai | Orca | Đề xuất cho Orrery |
|---|---|---|
| UI | Geist Variable, dự phòng Segoe UI | Geist, rồi Segoe UI, Segoe UI Symbol, Segoe UI Emoji |
| Terminal trên Windows | Cascadia Mono (`terminal-platform-defaults.ts:7`) | giữ Cascadia Mono đang bundle |
| Code trong chat, editor | theo font terminal (`editor-typography.ts`) | giữ `fonts::mono()` |

File Geist:
- Trong Orca: `src/renderer/src/assets/fonts/Geist-Variable.woff2`, bản 1.802, trục wght 100-900, 728 ký tự. Bản tĩnh `docs/site/src/assets/fonts/Geist-Regular.ttf` và `Geist-Bold.ttf`.
- Nguồn tải chính thức: release của `https://github.com/vercel/geist-font`, hoặc gói npm `@fontsource-variable/geist` (cùng đường với `geist-mono` mà `scripts/gen-fonts.mjs` đang dùng). Chưa cài trong repo.
- Giấy phép SIL OFL 1.1, © 2024 The Geist Project Authors. Phải thêm vào `assets/fonts/LICENSES.txt`.
- GPUI cần `.ttf`, không nhận woff2: lấy ttf từ release hoặc cho qua bước chuyển của `scripts/gen-fonts-native.mjs`.

Bộ chữ tiếng Việt, kiểm bằng fontTools đọc bảng cmap:
- ĐỦ toàn bộ chữ cái tiếng Việt dựng sẵn, hoa và thường, kể cả Ă Â Đ Ê Ô Ơ Ư và 5 dấu thanh. Kết quả giống nhau ở bản variable và 2 bản tĩnh.
- THIẾU: ₫ (U+20AB), ⌘ (U+2318), ✓ (U+2713), ✕ (U+2715).
- Dự phòng: ₫ qua Segoe UI, 3 ký hiệu còn lại qua Segoe UI Symbol. UI nên dùng icon SVG cho tick và X. Phím trên Windows là chữ `Ctrl`, không cần ⌘.

Chỗ nối: `ui/fonts.rs:40` (`ui_family()` trả "Segoe UI Variable Text"), `:13` (`FILES`), `:64` (`system_ui()`), `ui/fonts_data.rs`, catalog `core_vm::fonts`. Người đã chọn font riêng thì giữ nguyên.

### 3.2 Bậc chữ

px / line-height px. Nguồn: khối `@theme` `main.css:42-240` và mặc định Tailwind.

| Bậc Orca | Cỡ / dòng | Dùng cho | Orrery gần nhất |
|---|---|---|---|
| 3xs | 10 / 14 | số đếm, badge nhỏ, tag trong settings | không có |
| 2xs | 11 / 16 | meta card, header pane, dòng agent, đường dẫn | XS 11.5 |
| xs | 12 / 16 | tab, status bar, hàng file, tooltip, mô tả | SM 12 |
| settings-detail | 12.5 / 1.35 | chi tiết settings | không có |
| 13 (viết thẳng) | 13 / 16 hoặc 20 | mục nav, tên session, menu, mô tả dialog | BASE 13 |
| sm | 14 / 20 | nút mặc định, input, chữ chat, nhãn settings, toast | MD 14 |
| settings-heading, dialog | 15 / 1.4 | tiêu đề dialog, nhóm settings | LG 15 |
| lg | 18 / 28 | tiêu đề dialog kiểu cũ | không có |
| xl, 2xl | 20 / 28, 24 / 32 | tên trang settings | không có |

Bậc cần thêm: 10, 11, 12.5, 18, 20, 24. XS đổi 11.5 thành 11 khi dùng 2 theme mới.

Độ đậm: 400 mặc định, 500 cho nút, tab, nav; 600 cho tiêu đề, tên project; 700 cho chữ cái trạng thái git.

Giãn chữ: body 0.01em, chat 0, nhãn nhóm viết hoa 0.05em. GPUI 0.3.16 không có letter-spacing nên bỏ qua: ở cỡ 13 lệch 0.13px mỗi chữ, dòng 40 chữ ngắn hơn Orca khoảng 5px.

### 3.3 Chữ terminal, editor, diff

| | Orca | Orrery |
|---|---|---|
| Cỡ terminal | 14 (`default-global-settings.ts:84-115`) | 13 (`vm/prefs.rs:10`), max 22 |
| Dòng terminal | 1.0 | 1.25 (`term/font.rs:5`) |
| Độ đậm trên Windows | 400, chữ đậm 700 | 400 |
| Con trỏ | khối, nhấp nháy | thanh (`term/session.rs:16`) |
| Editor | theo cỡ terminal, dự phòng 13 | 12 |
| Diff | cỡ editor trừ 0.5 (`editor-font-zoom.ts:26`) | 12, dòng 18 |
| Dòng editor | mặc định của Monaco; phần tự cao dùng cỡ × 1.45 (`MonacoEditor.tsx:136`) | 18 |
