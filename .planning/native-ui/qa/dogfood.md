# Quy trình dogfood kênh Preview (G3 đến G5)

Nguồn: SPEC-09 mục 8.2, quyết định C12, C13, Q9. Từ G3 đến G5 chủ nhân dùng Orrery Preview hằng ngày, song song bản chính (không chạy cùng lúc, khoá single-instance). Sau G5 thay bản chính thì dừng kênh Preview; từ G6 không áp mục này.

## Hằng ngày

1. Mở Orrery Preview (`Orrery Preview.exe` / app Preview trên mac) làm công cụ chính, không dùng bản 4.x cùng lúc.
2. Gặp lỗi: bấm nút "báo lỗi" có sẵn (`v90-bug-report`; bản native có từ G10) hoặc nói trong chat. Con ghi `bug_pool` theo `bug_pool/README.md`.
3. Ghi 1 dòng vào cuối `.planning/native-ui/qa/dogfood-log.md` (tạo khi bắt đầu, cột: ngày, nền tảng, bản, crash Y/N, mất dữ liệu Y/N, ghi chú).

## Metrics (công tắc)

- Công tắc "Ghi metrics Preview": mặc định TẮT (Q9), chỉ có ở kênh Preview, chỉ máy chủ nhân, chỉ ghi local, không gửi đi đâu.
- Khi bật: mỗi 5 phút ghi 1 dòng CSV vào `docs/perf/native/preview-<os>-<yyyymmdd>.csv`, cột `ts,rssPrivate,cpu,frames_p95_ms,frames_n,threads,handles,visible`. Không có dữ liệu nội dung (không title, path, prompt).
- Lấy số từ `metrics` của bridge (SPEC-09 mục 4.2, 6.2); không đo được thì để trống, không điền số bịa.
- Cuối mỗi ngày `Orrery.exe` ghi thêm `shell.log` cạnh CSV. Tên key và vị trí công tắc do WP settings quyết, ghi vào đây khi chốt: `<key>`.

## Hằng tuần

`node apps/e2e-native/perf/report.mjs` (WP-09.8a) ra báo cáo từ CSV Preview: RAM, CPU lúc ẩn, số lần crash. Dán tóm tắt vào `.planning/native-ui/PROGRESS.md` (do chủ nhân hoặc main ghi, file này là hot file).

## Điều kiện qua G5

- 5 ngày liên tiếp không crash. "Crash" (R1B-32): process app chết ngoài ý user, hoặc `orrery-core` chết, hoặc webview fallback `Crashed` lặp. Có 1 crash thì đếm lại từ 0.
- Không mất dữ liệu.
- Mọi lỗi mức cao đã có test lớp thấp tái hiện (entry `bug_pool` có mục "Test tái hiện").
- `shell.log` không dòng lỗi mới ngoài allowlist.
