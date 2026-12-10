# GPUI_PIN: cặp pin GPUI cho apps/win

Chốt ngày 10/12/2026 bởi WP-05.0 (SPEC-05 mục 2, X21). Spike chứng minh: `spikes/native/s0-pin/` (số đo ở `REPORT.md` cùng thư mục).

## 1. Cặp pin

| Thành phần | Giá trị |
|---|---|
| gpui-kit | `=0.13.0` (crates.io, Apache-2.0; repo `longbridge/gpui-kit`) |
| gpui-component | `0.13.0` (kéo theo bởi gpui-kit, package `gpui-component`, tên khớp spec) |
| GPUI | package `gpui-pre`, `=0.3.16` (Apache-2.0; snapshot của `zed@344bcda06a42124147911e689684d48a8853ef6b`, commit 06/12/2026 11:08 UTC, tên crate đúng như spec, đã kiểm bằng `cargo info` và `gh api`) |
| Platform | package `gpui-pre-platform =0.3.16` (spec ghi `gpui_platform`, đó là tên lib; tên package là `gpui-pre-platform`) |
| Rust toolchain | **>= 1.100** (stable 1.99.0 hỏng, xem mục 6). Đã build xanh với `1.100.1` và nightly 1.101 (2026-10-16). Spike ghim `rust-toolchain.toml` = `1.100.1` |
| `Cargo.lock` | 809 package, không có nguồn git, sha256 `ed1ca0201d844d0e7c3bd888162128e884b48369da0184abb1a7aa453e861e97` |

Ghi chú: `gpui-kit 0.13.0` tự khai `gpui-pre = "=0.3.16"` nên cặp là một khối; app vẫn khai thêm `gpui = { package = "gpui-pre", version = "=0.3.16" }` để pin tường minh.

## 2. Crate snapshot con (từ Cargo.lock)

Họ `gpui-pre*` (đều 0.3.16, Apache-2.0): `gpui-pre`, `gpui-pre-macros`, `gpui-pre-platform`, `gpui-pre-windows` (backend Windows, trả lời câu "gpui-pre-windows?" ở SPEC-05 mục 2.3: đúng tên), `gpui-pre-d3d11` (renderer DirectX 11), `gpui-pre-refineable`, `gpui-pre-derive-refineable`, `gpui-pre-scheduler`, `gpui-pre-shared-string`, `gpui-pre-sum-tree`, `gpui-pre-util`, `gpui-pre-http-client`. Chỉ có mặt trong lock (không vào đồ thị Windows): `gpui-pre-apple`, `-ios`, `-macos`, `-linux`, `-wgpu`, `-web`, `-reqwest`.
Họ kit (0.13.0): `gpui-kit`, `gpui-base`, `gpui-component`, `gpui-component-macros`, `gpui-kit-assets`.
Họ `gpui-fast*` (0.1.22, 12 crate, backend thay thế tuỳ chọn của gpui-kit): nằm trong lock nhưng không bật, không vào đồ thị build.
Fork Zed phụ: `zed-font-kit`, `zed-scap`, `zed-xim`. Truy cập trợ năng: `accesskit 0.25.2`, `accesskit_windows 0.35.3`.
Đồ thị Windows (`x86_64-pc-windows-msvc`, normal + build): 384 crate duy nhất (tên + bản), trong 809 của lock. `windows` chỉ có 1 bản (`0.62.2`), `apps/win` nên dùng cùng bản này.

## 3. Crate trùng bản (`cargo tree -d`, R10)

Trùng thật giữa các bản chính: `bitflags` 1.3.2 và 2.13.2, `getrandom` 0.3.4 và 0.4.4, `itertools` 0.11.0 và 0.14.0, `jiff` 0.2.46 (GPUI) và 1.1.1 (gpui-base, gpui-component) cùng `jiff-core`, `jiff-tzdb`, `jiff-tzdb-platform`, `miniz_oxide` 0.8.9 và 0.9.1, `rand` 0.8.8 và 0.9.5, `rand_core` 0.6.4 và 0.9.5, `serde_spanned` 0.6.9 và 1.1.3, `spin` 0.9.9 và 0.10.1, `syn` 2.0.119 và 3.0.10, `toml` 0.8.23 và 1.2.3 (cùng `toml_datetime`, `toml_edit`), `windows-link` 0.2.1 và 0.101.0, `windows-sys` 0.61.2 và 0.101.0, `winnow` 0.7.15 và 1.0.5. Các dòng còn lại trong `cargo tree -d` là cùng bản khác tập feature (không thêm mã). Không có trùng ở crate nặng (`windows`, `image`, `serde`). `jiff` hai bản (cả hai nhúng tzdb) là chỗ tốn dung lượng nhất, chờ upstream gộp.

## 4. License và cargo deny (R1A-27)

- `spikes/native/s0-pin/deny.toml` (bản chuẩn; đề xuất vị trí cho app: `apps/win/deny.toml`, copy nguyên, bỏ `[licenses.private]` nếu crate `apps/win` có `license`): cho phép MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode-3.0, CC0-1.0, BSL-1.0, CDLA-Permissive-2.0, OFL-1.1, **0BSD** (thêm: `enum-iterator` 2.3.0 và `enum-iterator-derive` 1.5.0 của gpui-component dùng, permissive tương đương public domain; chờ chủ nhân biết, không đổi quyết định đã chốt vì danh sách spec không liệt kê 0BSD), **MPL-2.0**.
- GPL, AGPL, LGPL bị cấm vì không nằm trong `allow` (cargo-deny 0.22 dùng allow-list, không còn khoá `deny`).
- Lý do MPL-2.0 (không ghi trong `deny.toml` vì luật không comment): crate `option-ext 0.2.0` (MPL-2.0, copyleft cấp file), vào qua `dirs-sys` > `shellexpand` > `rust-embed-impl` là **proc-macro chạy lúc biên dịch**, không link vào exe. Trên các target khác còn qua `zed-font-kit` (mac/linux). Không sửa file của crate này nên nghĩa vụ MPL không phát sinh.
- Kết quả: `cargo deny check licenses` (target `x86_64-pc-windows-msvc`) = **licenses ok** (cargo-deny 0.22.3). `cargo deny --all-features list` (mọi target): chỉ có thêm `MIT-0` và `Unlicense` ở dạng dual với MIT (dunce, các crate `X OR MIT`), không có license ngoài danh sách.
- `bans.multiple-versions = "warn"`: chỉ cảnh báo trùng bản (mục 3).
- Số `crate` thiếu `license` hợp lệ: 0 (app spike dùng `[licenses.private] ignore = true`).

## 5. Mirror vendor và lệnh tái tạo (R1A-19)

Thư mục `vendor/` KHÔNG commit (1191 MB, 808 crate đủ mọi target; đã nằm trong `.gitignore` của spike). Commit: `Cargo.lock`, `deny.toml`, `rust-toolchain.toml`, `.cargo/config.toml.mirror`.

Tái tạo (PowerShell hoặc bash, trong thư mục app có `Cargo.lock`):

```
cargo vendor vendor
```

Cargo in sẵn khối `[source]` cần dán; file mẫu là `.cargo/config.toml.mirror`:

```
[source.crates-io]
replace-with = "vendored-sources"

[source.vendored-sources]
directory = "vendor"
```

Dùng mirror: `Copy-Item .cargo\config.toml.mirror .cargo\config.toml`, rồi `$env:CARGO_NET_OFFLINE='true'; cargo build --locked -j 6`. Muốn quay lại crates.io thì xoá `.cargo\config.toml`. Checksum kiểm mirror không bị sửa: `Cargo.lock` sha256 ở mục 1; hash gộp 808 file `.cargo-checksum.json` (sắp theo tên crate) ngày 10/12/2026 là `7e570526af1945d93ecee3ed1d9b36afd8baf810882cf052f6d92705612e4378`, tính bằng:

```
cd vendor; ls | sort | while read d; do sha256sum "$d/.cargo-checksum.json"; done | cut -c1-64 | sha256sum
```

(đã chạy lại đúng lệnh này, ra cùng hash.) Mirror dài hạn: đẩy `vendor/` lên repo git private của chủ nhân (cần chủ nhân tạo repo, agent không có quyền); trước đó chỉ cần chạy lại `cargo vendor` từ `Cargo.lock` đã commit (crate bị yank vẫn tải được nếu đã có trong lock, nhưng nếu crates.io gỡ hẳn thì mất, nên mirror ngoài repo vẫn cần).

## 6. Phương án B (nếu gpui-kit ngừng ra bản)

Chưa chạy thử (clone Zed nặng, ngoài phạm vi 05.0). Cơ sở đã kiểm: commit `344bcda06a42124147911e689684d48a8853ef6b` tồn tại trên `zed-industries/zed` (`gh api`: 2026-12-06T11:08:26Z, "context_server: Send notifications/cancelled when request times out (#67919)"). Cách: `[patch.crates-io]` trong `apps/win/Cargo.toml` (hoặc `.cargo/config.toml`) trỏ từng crate snapshot về crate tương ứng trong workspace Zed cùng rev, ví dụ:

```
[patch.crates-io]
gpui-pre = { package = "gpui", git = "https://github.com/zed-industries/zed", rev = "344bcda06a42124147911e689684d48a8853ef6b" }
```

Phải lặp cho `gpui-pre-windows` (Zed: `gpui_windows`), `-d3d11` (`gpui_d3d11`), `-platform` (`gpui_platform`), `-util` (`util`), `-scheduler`, `-sum-tree`, `-refineable`, `-macros`, `-shared-string`, `-http-client`. Tên package trong Zed khác tên snapshot, cargo có thể từ chối `package =` trong `[patch]` hoặc đòi khớp tên; khi đó dùng `[patch]` kèm bản fork `Cargo.toml` đổi tên. Đây là phần "tự giải xung đột": 100% chi phí ở lúc phải dùng. Rủi ro đọc ra: license Apache-2.0 các crate GPUI, các crate app khác của Zed GPL cấm kéo vào.

## 7. Kiểm theo SPEC-05 (trên vendor, cặp pin này)

| Mục | Kết quả |
|---|---|
| IME `ImmSetCandidateWindow` | CÓ: `gpui-pre-windows/src/events.rs:685` (kèm `ImmSetCompositionWindow` dòng 673, trong `handle_ime_position`). Số PR #46545 không kiểm được từ crate (không có lịch sử git), chỉ xác nhận mã có mặt |
| `aria_label`, `accessibility_id`, `role` | CÓ: `gpui-pre/src/elements/div.rs:1356` (`role`), `:1372` (`accessibility_id`), `:1378` (`aria_label`); AccessKit 0.25.2 + `accesskit_windows` 0.35.3 trong đồ thị |
| feature `windows-manifest` | **SPEC SAI** (SPEC-05:82, 1.2): feature có (`gpui-pre/Cargo.toml:89`, nằm trong `default`) nhưng `gpui-pre-platform/Cargo.toml:142` bật bắt buộc `features = ["windows-manifest"]` cho target Windows, nên **không tắt được** bằng feature của app. Manifest GPUI nhúng (`gpui-pre/resources/windows/gpui.manifest.xml`) đã có `PerMonitorV2`, `asInvoker`, supportedOS Win10, Common-Controls 6, heapType SegmentHeap. Đề xuất: `build.rs` của `apps/win` KHÔNG nhúng manifest thứ hai (trùng tài nguyên manifest sẽ lỗi link), chỉ nhúng icon + version resource; cần manifest riêng (vd `longPathAware`) thì `[patch]` `gpui-pre-platform` để bỏ feature. Biến thể `gpui-fast` có `windows-manifest-provided-by-host` nhưng không phải cặp pin này |
| Tên trường titlebar của `WindowOptions` | `WindowOptions.titlebar: Option<TitlebarOptions>`; `TitlebarOptions { title: Option<SharedString>, appears_transparent: bool, traffic_light_position: Option<Point<Pixels>> }` (`gpui-pre/src/platform.rs:2786`, `:3003`). **Cạm bẫy**: `titlebar = None` trên Windows nghĩa là ẨN titlebar (`gpui-pre-windows/src/window.rs:487-491`, `unwrap_or(true)`). Titlebar hệ thống (C9) cần `titlebar: Some(TitlebarOptions { appears_transparent: false, title: Some(..), .. })`. Đã chạy thật: cửa sổ có tiêu đề "Orrery s0-pin" |
| `tab_index` / `focus_next` | CÓ: `FocusHandle::tab_index(isize)` / `tab_stop(bool)` (`gpui-pre/src/window.rs:589`, `:600`), `Window::focus_next` / `focus_prev` (`:3031`, `:3042`), element `.tab_stop()`, `.tab_index()`, `.tab_group()` (`div.rs:823-843`), bảng `tab_stop.rs`. Kit không cần tự giữ thứ tự Tab theo `FocusScope`, chỉ cần quyết định F6 giữa vùng |
| `DWMWA_USE_IMMERSIVE_DARK_MODE` | CÓ ở `gpui-pre-windows/src/util.rs:141` (khớp SPEC-05 3.1) |
| `register_url_scheme` Windows | vẫn "unimplemented" (`gpui-pre-windows/src/platform.rs:1158-1159`), khớp spec mục 0 điều 3 |
| `show_system_notification` / `on_system_sleep` | CÓ (`app.rs:2229`, `:1964`; Windows `platform.rs:947`, `:883`) |

## 8. Câu cho chủ nhân (câu `gpui`, X21)

Con đã làm theo mặc định (cặp pin này). Chủ nhân duyệt hoặc đổi:

1. Duyệt cặp `gpui-kit =0.13.0` + `gpui-pre =0.3.16` (= zed@344bcda) thay "pin git rev repo Zed"? (G0)
2. Toolchain Rust của repo cho `apps/win` nâng lên **>= 1.100** (stable 1.99 không build được snapshot này). Repo core/shell đang chạy 1.99, có cần `rust-toolchain.toml` riêng cho `apps/win` và CI?
3. Cho phép license `0BSD` trong `deny.toml` (2 crate `enum-iterator`)?
4. Tạo repo git private làm mirror `vendor/` dài hạn (mục 5)?
5. Chấp nhận `windows-manifest` của GPUI không tắt được; manifest app thêm qua `[patch]` khi cần (mục 7)?

## 9. Số đo

Xem `spikes/native/s0-pin/REPORT.md`.
