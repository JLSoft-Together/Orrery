# win-find: mở nhanh, tìm chữ, TODO (`apps/win`, WIN-FIND6)

| File | Vai trò |
|---|---|
| `apps/win/src/vm/find.rs::FindSource` | Nguồn danh sách file, tìm, TODO; host ở `vm/find_host.rs`, mẫu ở `vm/find_sample.rs` |
| `apps/core/crates/host-core/src/find.rs` | Gọi core-desk `preview/search.rs`, cache danh sách file |
| `apps/win/src/vm/quick_open.rs` | Xếp hạng, `file:dòng`, file gần đây theo root |
| `apps/win/src/vm/explorer_find.rs`, `explorer_tabs.rs` | Model Search, TODO, tab |
| `apps/win/src/features/quickopen/view.rs::QuickOpenView` | Hộp mở nhanh (Ctrl+Shift+P) |
| `apps/win/src/features/files/explore.rs::ExplorePane` | Tab Files / Search / TODO trong pane Files |
| `apps/win/src/features/files/registry.rs` | Tìm view Files đang mở theo root (Alt+Shift+F) |

- Test dùng `StartOpts::default()` nên không mở PTY thật (`term::LocalPty`); `boot::args::parse` bật PTY cho app.

Orca OP7: hộp mở nhanh rộng 660, hàng 28, dùng chung số đo `apps/win/src/ui/kit/quick_look.rs` (palette và switcher cùng khung); `features/quickopen/render.rs` import `quick_look as look`.
- `apps/win/src/vm/find.rs::FindSource::marks`: Trạng thái git từng file cho cây Files (mặc định rỗng; host chạy `git status`).
