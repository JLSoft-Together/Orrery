---
date: 2026-12-16
project: Orrery
category: ui
tags: [mac, swiftui, pill, tab, capsule, continuous, rounded-rectangle, stroke]
status: fixed
files: [apps/mac/Sources/OrreryUI/Theme/PaneChrome.swift::pill]
---

# Tab pill đang chọn (mac) có 2 vạch ở hai đầu trái / phải

## Triệu chứng
Snapshot `testPaneCard` / `testPillTab`: tab active (nền + viền accent) có mấu / vạch nhỏ ở giữa cạnh trái và phải.

## Nguyên nhân
`RoundedRectangle(cornerRadius: tabRadius, style: .continuous)` với `tabRadius = tabHeight / 2`. Góc `.continuous` khi bán kính bằng nửa chiều cao vẽ lẹm ở giữa hai đầu, `strokeBorder` làm lộ thành 2 vạch.

## Solution
`pill` trả `Capsule(style: .circular)`; nền, viền, `contentShape` dùng chung shape này (quyết định 15/12: 1 shape cho nền + viền + clip). Khi bán kính = nửa chiều cao luôn dùng `Capsule`, không dùng `RoundedRectangle(.continuous)`.
