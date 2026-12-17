---
date: 2026-12-17
project: Orrery
category: ui
platform: win
version: 1c29efcd
tags: [gpui, flex, flex_none, max_h, menu, row, text_size, diff, hunk]
status: fixed
files: [apps/win/src/features/changes/render_opts.rs::options_layer, apps/win/src/ui/kit/diffview.rs::gap_row]
---

# Dòng menu bị ép sát và tiêu đề đoạn diff đè dòng code (GPUI)

## Triệu chứng
Menu tuỳ chọn diff: dòng cao ~17px thay vì 32px, không cuộn. Diff Inline: tiêu đề `@@ ... @@` chữ to, đè lên dòng code ngay dưới.

## Bước tái hiện
Cảnh `win-diff-options` của harness `scene_shots`.

## Test tái hiện
`apps/win/tests/scene_support/tools.rs` cảnh `win-diff-options` (so ảnh, L4). Chưa có test logic.

## Nguyên nhân
- Danh sách `flex_col` + `max_h`: con có `h()` cố định vẫn bị co khi tổng chiều cao vượt max, nên không bao giờ cuộn.
- `gap_row` cao đúng 1 dòng code nhưng không đặt `text_size`, chữ lấy cỡ mặc định của cửa sổ.

## Solution
Con của danh sách cuộn luôn có `.flex_none()`. Hàng cao cố định thì tự đặt `text_size`.
