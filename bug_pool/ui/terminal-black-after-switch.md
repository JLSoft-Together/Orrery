---
date: 2026-12-14
project: Orrery
category: ui
tags: [xterm, webgl, texture-atlas, v-show, repaint, terminal]
status: fixed
files: [apps/web/src/features/workspace/composables/term/useTermView.ts::repaint, apps/web/src/features/workspace/components/TermPane.vue]
---

# Terminal bị xé hình / phủ đen khi quay lại session sau một lúc

## Triệu chứng
Chuyển sang session khác một lúc, quay lại thì terminal đen hoặc xé, phải zoom mới hết.

## Nguyên nhân
Pane ẩn bằng v-show, WebGL texture atlas cũ; hiện lại cùng kích thước nên fit không vẽ lại.

## Solution
`repaint()`: rAF, `clearTextureAtlas()` khi có WebGL rồi `refresh(0, rows-1)`; gọi khi pane hiện lại, `visibilitychange` và `focus` cửa sổ.
