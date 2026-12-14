# WIN project-panes: báo cáo nguyên nhân fail

## Triệu chứng

- Baseline Windows 4.1.0: `project-panes` fail 3/3 run (exit 1), cả lần chạy đầu (`.jin/logs/e2e-baseline-win-1012.log:98-100`) lẫn rerun (`.jin/logs/e2e-baseline-win-rerun.log:23-25`). CSV `docs/qa/native/e2e-baseline-4.1-win.csv:30`: `fail,fail,fail,fail,yes,exit 1`.
- Output từng run (`.jin/logs/e2e-baseline-out/project-panes-run{1,2,3}.log`): toàn bộ 22 assert in ra `PASS` (2, 3, 4, 5 terminal, layout, focus, "another project opens its own tab", "5th terminal joins its group"). Không có dòng `FAIL` nào.
- Sau dòng PASS cuối, node crash:

```
Error: EPERM, Permission denied: \\?\C:\Users\dauph\AppData\Local\Temp\ccm-e2e-group-2gNapj '\\?\C:\Users\dauph\AppData\Local\Temp\ccm-e2e-group-2gNapj'
    at Object.rmSync (node:fs:1235:18)
    at F:\work\web\Orrery\apps\shell\e2e\project-panes.cjs:101:38 {
  errno: 1, code: 'EPERM', syscall: 'rm'
```

## Nguyên nhân gốc

Lỗi script test, không phải lỗi app.

- `apps/shell/e2e/project-panes.cjs:99-102`: trong `finally`, `app.stop()` rồi `fs.rmSync(d, { recursive: true, force: true })` cho thư mục tạm `DIR` (dòng 11), không có `try/catch`.
- `DIR` là cwd của 5 terminal shell mà test mở qua `workspace.open('shell', DIR)` và nút "+" (dòng 58, 25-30). Trên Windows, một thư mục đang là cwd của tiến trình (shell / conhost / PTY) không xoá được. `app.stop()` (`apps/shell/e2e/cdp.cjs:186-191`) chạy `taskkill /T /F` rồi trả về ngay, tiến trình con còn giữ handle tới thời điểm `rmSync` chạy (hoặc shell nằm ngoài cây tiến trình của exe vì PTY/conhost) nên ra `EPERM`. Trên mac xoá thư mục đang là cwd vẫn được nên không lỗi.
- `rmSync` ném exception trong `finally`, nên `process.exit(0)` ở dòng 102 không chạy, node thoát exit 1. Runner baseline chỉ nhìn exit code nên ghi `fail`. Cũng vì crash trước dòng 100 nên `results-project-panes.txt` không được ghi.
- Đối chiếu: các script khác bọc đúng chỗ này bằng `try { fs.rmSync(DIR, { recursive: true, force: true }) } catch {}` (`diff.cjs:212`, `explorer.cjs:217`, `minimap.cjs:69`, `loose-kit.cjs:82`...). Riêng `project-panes.cjs` thiếu.

## Đề xuất sửa (chưa làm, bản 4.1 không sửa)

Trong `apps/shell/e2e/project-panes.cjs:101`, bọc `rmSync` bằng `try { ... } catch {}` như các script khác (có thể thêm `maxRetries: 5, retryDelay: 200` cho Windows). Cân nhắc đợi ngắn sau `app.stop()` để shell thoát hẳn. Không cần đổi code app.

Trong phân loại baseline, nên đánh dấu `project-panes` là "pass về chức năng, fail do cleanup Windows" thay vì fail thật.

## Độ tin cậy

Cao (khoảng 95%). Bằng chứng trực tiếp: 3/3 log có đủ PASS rồi stack trace chỉ đúng `project-panes.cjs:101`. Phần chưa kiểm chứng bằng chạy thật: chính xác tiến trình nào giữ handle (shell con hay conhost), nhưng không ảnh hưởng kết luận vì app không có lỗi nào trong các assert.
