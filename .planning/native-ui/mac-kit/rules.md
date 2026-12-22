# Luật chung cho subagent (Orrery, đợt mac M)

Làm thẳng trong `/Users/jin/work/web/Orrery` (không worktree), là agent duy nhất đang sửa code. Chỉ đụng file thuộc gói. Đọc trước: `CLAUDE.md`, `.code_index/lookup.md`, `.planning/PLAN-2026-12-22-mac-parity.md`, mục của gói trong `.planning/native-ui/GAP-mac-native.md`, 1-2 slice `.code_index/mac-*.md`, skill `~/.claude/skills/ios-swiftui-conventions/SKILL.md` (phần hợp với macOS). Tìm code: `node ~/.claude/jin/scripts/kb.mjs explore "<từ khoá>" --budget 4000`, rồi `rtk proxy rg`.

Code:
- KHÔNG viết comment trong code, mọi loại. Comment cũ để nguyên.
- Hành vi và câu chữ theo app Windows (`apps/win/src`). Logic thuần đã có ở `core-vm` thì dùng qua FFI (file FFI mới trong `apps/core/crates/ffi-swift/src`), không viết bản thứ hai. Đổi FFI thì chạy `CARGO_BUILD_JOBS=4 node scripts/mac-core.mjs` (KHÔNG đặt `CARGO_TARGET_DIR`), không sửa tay file sinh trong `OrreryFFI`.
- File max 400 dòng; `apps/mac/Sources/Router/AppModel.swift` max 300 và không thêm vào, dùng extension riêng. Không import chéo giữa các Feature.
- Dùng lại `OrreryUI/Kit`. Màu qua token theme. Status = icon + chữ + màu. Không gradient, không blur, không cuộn ngang. Có nhãn VoiceOver.
- Mọi chuỗi UI qua i18n en + vi (`Localizable.xcstrings`, kiểm `JSON.parse` sau khi sửa) hoặc catalog `ui-base`. "max" không "trần"; không em dash, không dấu chấm giữa.
- Main thread không chờ I/O. Có trạng thái đang tải giữ đúng kích thước, lỗi + thử lại, rỗng. Kết quả muộn của lần gọi cũ bị bỏ.
- Che secret trước khi hiện hoặc ghi log. Không log nội dung người dùng.
- Mỗi thao tác xoá / ghi đè đúng 1 confirm; core đã hỏi (`host-core/src/hosts/confirm.rs`) thì app không hỏi lại.
- Không polling dày. Không tự gửi prompt cho agent.

Kiểm:
- Hành vi nào thêm thì có test, gồm đường lỗi và kết quả về muộn. View mới có snapshot khi hợp lý (baseline mới chủ nhân duyệt sau).
- Đang sửa: `swift test -j 4 --filter <Tên>` trong `apps/mac`. Cuối gói: `swift test -j 4` 1 lần. Đổi core / FFI: `cargo test --locked -j 4 -p <crate>` và `-p layer-rules`, clippy crate đó `-D warnings`.
- Mỗi lúc 1 lệnh build. Lệnh dài ghi log vào `<scratchpad>/`, chỉ in dòng lỗi và tổng.
- Script cuối: `node scripts/native-arch-check.mjs`, `lint-ui-strings`, `lint-feedback`, `index-check` trong `scripts/`. Không để cảnh báo mới.
- Hook chặn vì máy tải cao thì chờ, không thêm `JIN_FORCE=1`.
- Cấm: vòng `while` / `until` + `sleep`, `pgrep -f`, `tail -f`, `npm run qa`, chạy app thật, đụng `~/Library/Application Support/ccm`, keyring thật, điện thoại qua adb. Test ghi file chỉ trong thư mục tạm.
- Không `git commit`, không push, không tạo subagent.

Xong: cập nhật `.code_index/mac-*.md` liên quan (max 8 KB mỗi file) + dòng lookup, không sửa `_meta.md`, PLAN, GAP, HANDOFF.

Báo cáo max 20 dòng: đã làm gì, file chính, số test thật (pass / fail), chỗ chưa làm và vì sao, chỗ reviewer nên soi. Không nói đã chạy thứ chưa chạy.

Chạy test nhanh hơn (vẫn đủ mọi test, không bỏ test chậm):
- Build 1 lần: `swift build --build-tests -j 4`. Sau đó chia các bundle test độc lập trong `.build/debug` thành 3 tới 4 nhóm và chạy cùng lúc trong 1 lệnh (`xcrun xctest <bundle>` mỗi nhóm một process, log riêng, `wait`, in tổng pass / fail từng nhóm). Nếu SwiftPM gộp thành 1 bundle thì dùng `-XCTest <Target>` để chia theo target.
- Nhóm nào đụng tài nguyên chung (UserDefaults, cổng, core thật, đo thời gian) thì chạy riêng, sau các nhóm khác. Test fail khi chạy song song thì chạy lại riêng để phân biệt, và báo rõ.
- Cargo: 1 lệnh gộp nhiều `-p` thay cho nhiều lệnh nối tiếp. Không chạy hai build cùng lúc.
