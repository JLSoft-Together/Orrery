# PUSH-PHONE11: báo cáo (vòng 2, sau review bảo mật)

## Cách làm
- Điện thoại gọi `branch.push` / `git.commit` → `host-core/src/remote/secret_gate.rs` → kênh nội bộ `desk:git-{push,commit}-{check,pinned}` (`core-desk/src/preview/ipc_guard.rs`). Bước 1 quét và lấy dấu vân tay, bước 2 kiểm lại quyền rồi chỉ chạy khi dấu vân tay còn khớp. DTO `ui-api` và cách gọi của máy tính không đổi.
- Chi tiết hành vi: `docs/remote-integration.md` mục 4.6.1.

| Mục | Đã làm |
|---|---|
| 1a | Bỏ TAB cuối, giải mã đường dẫn bọc ngoặc kép / octal (`secrets/walk.rs`) |
| 1b | File git báo nhị phân do `.gitattributes`: đọc 8000 byte đầu của blob, không có NUL thì quét với `--text` riêng file đó. Nhị phân thật bỏ qua. Tên dạng `.env` luôn tính là trúng (`secrets/blobs.rs`) |
| 1c | Bỏ max 1 MB / file và 4096 byte / dòng. Dòng dài quét theo đoạn 16 KB chồng 1 KB. Chỉ phần vượt 16 MB / 20 s thành `partial` |
| 2 | Lệnh từ điện thoại chỉ nhận allow đã có trên remote (hoặc commit gốc của phần chưa push); dòng `orrery-secret-allow` và chính file allow đều bị quét |
| 3 | `secret_gate_memo.rs`: cùng root + message + amend, đang chạy thì chờ kết quả chung, vừa xong (5 phút, stage chưa đổi) thì trả lại kết quả cũ |
| 4 | So SHA-256 của HEAD + `diff --cached --raw` trước quét, sau quét, ngay trước commit; lệch thì quét lại max 3 lần rồi hỏi |
| 5 | Lỗi sau xác nhận thành hộp "Push chưa xong: ..." / "Commit chưa xong: ...", Thử lại / Đóng |
| 6 | Kiểm quyền ngay trước lệnh thật; gắn push URL và HEAD; khoá root chuẩn hoá, `branch.*` chậm dùng chung 1 khoá / root cho mọi điện thoại; tên file dài không bị che |

`git.commit` timeout 120 s, không còn dùng khoá lệnh chậm (bỏ lỗi `busy` khi đang fetch của vòng 1).

## Test đỏ trước khi sửa
- Vòng 1: 6 test giao thức.
- Mục 1: 6 test trong `secrets_miss_tests.rs` đỏ trên code cũ.
- Mục 2 đến 7: test viết sau code, nên kiểm bằng cách gỡ các lớp bảo vệ rồi chạy lại: 4 / 4 test `ipc_guard` và 12 test `secret_gate` đỏ. Trả code lại thì xanh. Không phải đỏ trước đúng nghĩa.

## Số test
Main chạy lại 18/12: `host-core` + `core-desk` + `ui-api` 40 suite, 2621 pass, 0 fail, 3 ignored; clippy `-D warnings` sạch. Gateway Android: xem log `phone11-gateway`.

## Số đo (bản debug, Windows)
- Push `package-lock.json` 2,1 MB + bundle JS 1 dòng 1,5 MB: không bị chặn, quét 752 ms (trước khi thêm bộ lọc nhanh: 15 766 ms).
- 16 MB text đã stage: 2 421 ms, báo `partial`.

## `apps/win` (chỉ đọc)
- 1a không dính: `vm/secret_diff.rs:8` (`unquote`), `:39` (bỏ TAB).
- 1b không sót: `vm/git_process.rs:157` quét với `--text`. Đổi lại ảnh / file nén cũng bị quét nên có thể báo nhầm.
- 1c không dính: `vm/secret_diff.rs:139` đọc theo đoạn, không giới hạn cỡ file. Quá 200 chỗ thì cắt im lặng (`:73`).

## Đường còn hở
- Commit: còn vài chục ms giữa lần so cuối và lúc git ghi. Commit đúng cây đã quét phải bỏ qua hook hoặc đổi index, nên không làm.
- Hộp "Push nhánh lên remote?" đầu tiên chưa chốt hash: commit sạch chen vào lúc hộp đang mở vẫn được push.
- File UTF-16 (có NUL) bị coi là nhị phân, không quét, trừ tên dạng `.env`. Merge commit vẫn không được quét (`--no-merges`).
- Role `full` vẫn gõ được `git push` trong terminal.

## Main cần biết
- Bản Tauri không gọi `HostCore::use_prefs`: tắt "Kiểm secret" trên máy tính không có tác dụng với điện thoại, vẫn quét. Đã ghi vào docs.
- `ipc_git.rs` chỉ thêm 1 dòng đăng ký `ipc_guard`; dòng `sha` trong hook CI là của WIN-FIX12.

## CHƯA
- Chưa thử trên điện thoại thật, chưa chạy full suite và `npm run qa`.

## Commit message
`fix(remote): scan phone pushes and commits for secrets, pin what was checked and close silent scan gaps`
