# win-run-preview: Run sheets + Preview (W11 G11)

Đường vào: `apps/win/src/features/run/` và `apps/win/src/features/preview/`. Mọi sheet là `SheetModel` (`ui/kit/sheet.rs`), chuỗi ở `apps/win/i18n/w11/{en,vi}.json` (khoá `run.tools.* / run.cfg.* / run.envf.* / run.i18n.* / run.pv.*`).

| File | Vai trò |
|---|---|
| `run/render.rs` | hàng nút công cụ, bấm phát `RunUiEvent::Tool(RunTool, root, config)` -> `Root::open_run_tool` (`app/root_sheets.rs`) |
| `run/config.rs` | `ConfigSheet`: sửa field theo loại config (flutter / android / custom) + env của config; env mask `********` tới khi Hiện; Áp dụng chỉ đổi bản nháp, Lưu mới gọi `ccm:run-config-save`; Xoá qua confirm `ccm:run-config-delete`; thuần: `fields`, `set_field`, `parse_pair`, `config_json` |
| `run/envcheck.rs` | `EnvSheet`: `ccm:env-check`, giá trị luôn mask, Hiện gọi `ccm:env-reveal` đúng 1 key, giữ trong RAM, nạp lại thì xoá; nút nhờ agent thêm key thiếu (dán prompt, không Enter) |
| `run/i18n_scan.rs` | `I18nSheet`: `ccm:i18n-scan`, thiếu / thừa / giống bản gốc theo locale, nút nhờ agent dịch (max 40 key trong prompt) |
| `run/release.rs` | `ReleaseSheet`: `ccm:release-build-plan` (preflight) rồi `ccm:release-build-start`, CHỈ khi preflight xanh + 1 confirm (ngoại lệ 12) |
| `preview/layout.rs` | `LayoutSheet`: tab Layout / Drawable, `ccm:layout-status`, `ccm:layout-render` / `ccm:drawable-render` (máy 1080x2400, 420 dpi), tải kit `ccm:layout-download` qua confirm; ảnh mở bằng URL ngoài |
| `preview/flutter.rs` | `FlutterPreviewSheet`: `ccm:fwp-scan|start|show|stop`, sự kiện `ccm:fwp-state`, Start qua confirm |

Test: `apps/win/tests/w11_run.rs` (fake core, không gradle / adb / flutter thật) + unit trong từng file.

Chưa làm: dialog strings / scripts / libs, ghim + xoá history, toolchain + SDK, shots, APK offer, vẽ PNG preview ngay trong sheet, chọn device / theme / locale, `layouts-*`.
