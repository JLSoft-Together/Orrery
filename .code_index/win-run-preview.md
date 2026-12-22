# win-run-preview: Run sheets + Preview (W11 G11 + R3)

Đường vào: `apps/win/src/features/run/` và `apps/win/src/features/preview/`. Mọi sheet là `SheetModel` (`ui/kit/sheet.rs`), chuỗi ở `apps/win/i18n/w11/{en,vi}.json` (khoá `run.tools.* / run.cfg.* / run.envf.* / run.i18n.* / run.pv.* / run.hist.* / run.tc.* / run.libs.* / run.scripts.* / run.apk.*`).

| File | Vai trò |
|---|---|
| `run/render.rs` | hàng nút công cụ (10 tool), khối APK dưới thanh Start / Stop; bấm tool phát `RunUiEvent::Tool(RunTool, root, arg)` -> `Root::open_run_tool` (`app/root_sheets.rs`). `arg` = config id, riêng Toolchain / Libs = kind (`flutter` / `android`, từ `RunView::kind_hint`) |
| `run/config.rs` | `ConfigSheet`: sửa field + env (mask `********` tới khi Hiện); Lưu mới gọi `ccm:run-config-save`; Xoá qua confirm |
| `run/envcheck.rs` | `EnvSheet`: `ccm:env-check`, Hiện gọi `ccm:env-reveal` đúng 1 key, nạp lại thì xoá |
| `run/i18n_scan.rs` | `I18nSheet`: `ccm:i18n-scan` (đây cũng là phần "strings"), nút nhờ agent dịch (max 40 key) |
| `run/release.rs` | `ReleaseSheet`: `ccm:release-build-plan` rồi `ccm:release-build-start`, CHỈ khi preflight xanh + 1 confirm (ngoại lệ 12) |
| `run/history.rs` | `HistorySheet`: `ccm:run-history-list`, ghim `ccm:run-history-pin`, xoá `ccm:run-history-delete` qua 1 confirm; ghim lên đầu, rồi mới nhất; core trả `false` thì hiện note, không reload |
| `run/toolchain.rs` | `ToolchainSheet`: load 2 bước (`parse` trả `true` để nối): `ccm:run-settings` rồi `ccm:run-toolchain [root, kind]`; tab flutter / android; đặt Flutter SDK dự án `ccm:run-project-sdk-set` qua confirm + đường dẫn tuyệt đối, "Xoá" gửi null |
| `run/scripts.rs` | `ScriptsSheet`: `ccm:scripts`; "Dán" = `Step::Fill(run)`, không Enter, không chạy |
| `run/libs.rs` | `LibsSheet`: stage Read (`ccm:read-file`) -> Check (`ccm:libs-check`) -> Vulns (`ccm:libs-vulns`), parse + so version bằng `core_vm::run::lib_versions`; chỉ chạy khi bấm "Kiểm tra" (`started`); nút nhờ agent = `upgrade_prompt` |
| `run/apk.rs` | `parse_session_apk` (từ event `ccm:run-event` loại session, chỉ khi `apk.path` khác rỗng), `ccm:remote-offer-apk [sessionId]` chỉ trong `RunView::offer_apk` (click nút "Gửi APK cho phone", ngoại lệ 13); không có auto offer |
| `preview/layout.rs` | `LayoutSheet`: tab Layout / Drawable, `ccm:layout-render` / `ccm:drawable-render`; render xong trả `Step::Fetch` tải `pngUrl` về `$TEMP/orrery-win-preview/<fnv>.png`, `image()` trả đường dẫn để sheet vẽ; lỗi tải -> hàng `shot:err`; hàng tuỳ chọn Device / Theme (sáng-tối = `night`) / Locale (chỉ Layout), bấm "Đổi" xoay vòng |
| `preview/options.rs` | `PreviewOptions` (4 máy, night, 9 locale), `args()` dựng request, `shot_path` băm URL (FNV) để ảnh mới không dính cache gpui |
| `preview/flutter.rs` | `FlutterPreviewSheet`: `ccm:fwp-scan|start|show|stop`, `ccm:fwp-state`, Start qua confirm |
| `ui/kit/sheet_fetch.rs` | `Step::Fetch { url, dest }` (thêm ở `sheet.rs`): chạy `background_spawn`, chỉ http loopback (127.0.0.1 / localhost / [::1]), max 16 MiB, timeout 3s nối + 10s đọc, giải mã PNG bằng `image` ngoài UI thread để kiểm + lấy kích thước, ghi `.part` rồi rename; kết quả vào `SheetModel::replied("fetch", ..)` |

Test: `apps/win/tests/w11_run.rs` (G11 gốc) + `apps/win/tests/w11_run_r3.rs` (R3: history, toolchain, scripts, libs, preview PNG qua server loopback giả, device / locale, APK chỉ khi bấm); đều dùng fake core, không gradle / adb / flutter thật. Unit trong từng file.

Ghi chú: `layouts-*` là workspace layouts (đã có `features/launch/layouts_view.rs`), không thuộc preview.

S5 (22/12):
- `run/release_check.rs` `ReleaseCheckSheet`: chỉ `ccm:release-check [root]`, chuỗi lấy từ catalog `ui-base` qua `ui/i18n.rs::base_args`, timeout 30s + nút chạy lại.
- `run/shots.rs` `ShotsSheet`: max 3 thiết bị Android ready, chụp lần lượt; biến thể Sáng / Tối / Chữ lớn = `ccm:dev-variant apply` (1 confirm) -> đợi 2s -> `dev-screencap` -> `restore`. Đóng sheet: `Drop` đặt cờ + `restore`; `wrap_hub` (`Guarded`) restore lại khi `apply` về sau cờ. Core khoá theo serial cho `apply` / `restore`; restore lỗi hoặc thiết bị mất thì bỏ mark active nên lần thấy thiết bị sau trả lại ngay. `op: sweep` gọi nền lúc mở app và mở Shots (`Root::sweep_variants`). Không build / cài / mở app (bản Tauri có, core không có kênh gộp).
- Shots build + cài (W3): nút "Build, cài rồi chụp" (chỉ khi config đang chọn là android / flutter), `run/shots_build.rs`: confirm nêu thiết bị, `ccm:run-start {buildOnly}`, đợi `ccm:run-event` `stopped` + `apk`, `dev-install` (`-r -t`) + `dev-open-app` từng máy, 3 s rồi chụp. Không gỡ, không xoá dữ liệu. Đóng sheet: `run-stop` phiên build, `Guarded` chặn bước còn lại. Variant / restore ở `run/shots_batch.rs`.
- `ui/kit/sheet.rs`: `Step::Delay`, `SheetModel::timeout()` (trả lời muộn bị bỏ), `SheetRow.wrap`.

Chưa làm: `release-mark|verify|remember`, chọn style theme `@style/...` cho preview, tự mở preview từ Files.

Nhập cấu hình, kiểm bản build, so APK: `win-run-build.md`.
