---
date: 2026-12-17
project: Orrery
category: native
platform: win
version: c2dc4b4b
tags: [gpui, render, spawn, paging, git-log, duplicate]
status: fixed
files: [apps/win/src/features/gitlog/render.rs::request_more_later]
---

# Cuộn tới cuối Git Log tải liền 2 trang

## Triệu chứng
Nhấn End một lần, danh sách đi từ 500 lên 1200 commit thay vì 1000.

## Bước tái hiện
Repo hơn 1000 commit, mở Git Log, nhấn End.

## Test tái hiện
`apps/win/tests/git_log.rs::reaching_the_end_loads_the_next_page` (L3).

## Nguyên nhân
`render` gọi `cx.spawn` mỗi lần vẽ. Vài yêu cầu xếp hàng trước khi lượt tải đầu bắt đầu; yêu cầu thừa chạy sau khi trang đầu về, lúc cờ `loading_more` đã tắt, nên tải thêm trang nữa.

## Solution
Yêu cầu nhớ số commit lúc xếp hàng, chạy thì so lại, đã đổi thì bỏ.
