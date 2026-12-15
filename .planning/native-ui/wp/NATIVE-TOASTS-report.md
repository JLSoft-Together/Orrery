# NATIVE-TOASTS report: win + mac nhận `ccm:toasts` của lõi

Ngày 2026-12-16. Đóng treo 4 của WP-01.15a (chưa có consumer `ccm:toasts`). Mô tả: `.code_index/native-toasts.md`.

## Làm gì

- Win: `route_emit("ccm:toasts")` -> `UiCall::Toasts` -> `Root::set_toasts`; `toast_layer` vẽ chồng góc dưới phải bằng kit (`panel(Floating)`, icon + status + text, nút hành động, nút đóng, hover = `hold`). Bấm hành động = `act` rồi `dismiss`. Không có toast in-app trùng nguồn (chỉ `os/toast.rs` là OS notice).
- Mac: `MacUi.emit` lọc `ccm:toasts` -> `AppModel.coreToasts`; `CoreToastCard` (kit) xếp trên `ToastView` cục bộ. FFI mới `CoreHandle.toast_dismiss / toast_hold / toast_act`. `FfiToastPort` tuần tự bằng `AsyncStream` (act luôn tới trước dismiss).
- i18n: win `toast.close` (en + vi); mac dùng key có sẵn `banner.close`. Token mới `Size::TOAST_W` (win).

## File chính

- Win: `apps/win/src/app/toasts.rs`, `toasts_core.rs`, `host_bridge.rs:72` (route), `host_pump.rs` (handle), `root.rs` (field + layer), `window/core_boot.rs`.
- Mac: `apps/mac/Sources/OrreryBridge/CoreToasts.swift`, `OrreryUI/Kit/CoreToastCard.swift`, `Router/AppModel+CoreToasts.swift`, `Router/RootView.swift` (toastLayer), `AppShell/Core/MacUi.swift` (emit), `AppShell/AppController.swift` (hook + port).
- FFI: `apps/core/crates/ffi-swift/src/handle.rs` (3 hàm toast).

## Kiểm

- `apps/win`: `cargo test -j 2` = 483 pass / 0 fail (gồm 3 unit `toasts`, 1 `host_bridge`, 2 `tests/ui_toasts.rs`, arch test no-comment + <= 400 dòng); `cargo clippy --all-targets -- -D warnings` sạch (chỉ warning deprecated sẵn của host-core).
- `apps/core`: `cargo test --locked -j 2 -p ffi-swift` xanh (bridge.rs thêm kiểm 3 hàm toast: hold + dismiss mỗi lần emit 1 `ccm:toasts`, act id lạ không emit); `cargo clippy -p ffi-swift --all-targets --no-deps -- -D warnings` sạch.
- Mac: `node scripts/mac-core.mjs` (xcframework build lại) rồi `ORRERY_CORE_PREBUILT=1 swift test` toàn package: 0 failure (mới: `CoreToastsTests` 6, `CoreToastLookTests` 2). Lần đầu lỗi `OrreryCoreFFI.h modified since module built`: xoá `.build/out/Intermediates.noindex/SwiftExplicitPrecompiledModules` + `ModuleCache.noindex` là hết.
- `node scripts/lint-ui-strings.mjs`: 0 problem. `node scripts/index-check.mjs`: ok 88 file.

## Treo (cần agent / gói host-core)

1. Façade `host_core::facade` chưa có hàm toast. Win gọi `core.services().toasts.*` trực tiếp, mac qua FFI cùng đường đó. Đề xuất: thêm `facade::toast_{dismiss,hold,act}` để shell không đụng `services` (không tự thêm vì host-core có agent khác).
2. Không nơi nào gọi `ToastHub::on_action`: bấm nút hành động (vd Break `snooze`, toast `ci`) gửi `act` nhưng sink rỗng nên chưa có hiệu ứng; toast vẫn đóng. Cần host-core đăng ký sink cho mỗi nguồn push toast.
3. Hành động nhãn của menu toast (`ccm:menu-toast`, gõ phím qua `TermHub::answer_menu`) ở native là thông báo OS có nút (`HostUi::notify`), không phải `ccm:toasts`. Chưa kiểm bấm nút thông báo OS trên win / mac có gọi `menu_toast::activate` (win `host_bridge::notification` bỏ `Notice.actions`; mac đã chuyển actions sang `CoreNotice` nhưng chưa dò tới `activate`). Cần gói riêng cho nút thông báo OS.
4. Không có Esc đóng toast trên cả hai (`dismiss_top` của hub chưa có phím nối).
5. Mac: không có test cho `AppModel.closeCoreToast / actCoreToast` (chưa có harness dựng `AppModel`); logic 3 dòng, parse + port đã có test.
6. Chưa chạy app thật, không screenshot (theo quy định); chưa nhìn vị trí / cỡ thẻ bằng mắt.

Chưa commit (theo rule).
