# bug_pool

Kho lỗi đã gặp. Quy trình native UI: SPEC-09 mục 8.3.

## Khi nào ghi

Mỗi lỗi tìm thấy ở QA tay, dogfood Preview, E2E hoặc review: 1 entry.

## Vị trí và tên

`bug_pool/<khu>/<yyyy-mm-dd>-<slug>.md` (khu hiện có: `ui`, `config`; thêm khu khi cần: `core`, `native`, `remote`). Entry cũ chưa có tiền tố ngày giữ nguyên tên.

## Khuôn entry

```
---
date: yyyy-mm-dd
project: Orrery
category: <khu>
platform: win|mac|both
version: <bản app / commit>
tags: [tag1, tag2]
status: open|fixed
files: [path::Symbol]
---

# <tiêu đề 1 dòng>

## Triệu chứng
## Bước tái hiện
## Test tái hiện
<đường dẫn file + tên hàm; lớp thấp nhất làm được: L0 logic, L3 view, L5 chỉ tái hiện được cả luồng>
## Nguyên nhân
## Solution
```

Quy tắc:
1. Lỗi riêng 1 nền tảng ghi `platform: win` hoặc `mac`. Lỗi parity thì đưa thêm vào bảng parity của SPEC-08.
2. Mỗi entry kèm test ở lớp thấp nhất làm được. Chưa có test thì `status: open`.
3. Không ghi nội dung session, secret, token. Không comment trong code ví dụ.
4. QA tay: ô kết quả `FAIL <bug>` trỏ tới đường dẫn entry này.

## signatures.tsv

Mỗi lỗi có chữ ký nhận dạng được thì thêm 1 dòng vào `bug_pool/signatures.tsv`, 4 cột ngăn bằng TAB:

1. regex chữ ký lỗi (dùng với `grep -iE`, không chứa TAB)
2. tags, ngăn bằng dấu phẩy, không khoảng trắng
3. đường dẫn entry bỏ `bug_pool/` và đuôi `.md` (ví dụ `ui/terminal-vietnamese-ime`)
4. cách sửa 1 dòng

Dòng đầu bắt đầu bằng `#` là tiêu đề cột, giữ nguyên.
