# ui-api: ext, deepseek, backup, release, build, libs, awake typed (WP-02.17f)

Khung chung, bất biến: `ui-api.md`. Cách bọc như `ui-api-disk.md` / `ui-api-tele.md`: `bind::<Req, Resp>(desk, MODULE, channel)` (ở `git/fwd.rs`) bắt handler cũ qua `core_desk::Caller::handler` rồi đăng ký typed đè lên cùng kênh. State / service vẫn ở `core-desk`, không sửa.

| File | Kênh | Nội dung |
|---|---|---|
| `ui-api/src/extensions/{mod,types}.rs` | 9 `ccm:ext-*` | `ExtStatus`, `ExtMcpList`, `ExtResult {ok, code?, detail?}` (install / remove / project-toggle / login), `ExtSourceOutcome`, `ExtProjectOutcome`, `ExtUsageOutcome`; request `ExtInstallRequest` / `ExtRemoveRequest` / `ExtSourceRequest` / `ExtProjectToggleRequest` bọc `Lenient`, `values` là `ExtFieldValues` (Debug ẩn) |
| `ui-api/src/deepseek/{mod,types}.rs` | 9 `ccm:deepseek-*` | `DeepSeekStatus`, `DeepSeekResult`, `DeepSeekUpdateCheck`, `DeepSeekSyncResult`, event `DeepSeekEvent` (`ccm:deepseek-event`); `DeepSeekLoginReq` giữ key dạng `Value`, Debug ẩn |
| `ui-api/src/backup/{mod,types}.rs` | 4 `ccm:backup-*` | `BackupOutcome<T>` = `BackupFailure` hoặc `BackupExported` / `BackupPreview` / `BackupApplied` |
| `ui-api/src/release/{mod,types}.rs` | 4 `ccm:release-*` | `ReleaseOutcome<T>` = `ReleaseFailure` hoặc `ReleaseChecked` (`ReleaseApp`, `ReleaseFinding`) / `ReleaseVerified` |
| `ui-api/src/build_clean/{mod,types}.rs` | 3 `ccm:build-*` | `BuildProject`, `BuildCleanRequest`, `BuildCleanResult`, event `BuildProgress` (`ccm:build-event`) |
| `ui-api/src/libs/{mod,types}.rs` | 2 `ccm:libs-*` | `LibsRequest` (Lenient), `LibsOutcome<T>`, `LibsChecked` / `LibsVulnsChecked` |
| `ui-api/src/power/{mod,types}.rs` | 2 `ccm:awake-*` | `AwakeState` (cũng là payload `ccm:awake-event`). `desk:awake-*` nội bộ không typed |
| `ui-api/tests/contract_{ext,deepseek,libs,misc}.rs` | | so JSON cũ / typed từng bước, fixture `tests/contract/ccm_<kênh>[.fail].json` ghi bằng `UI_API_RECORD=1 cargo test -p ui-api --test contract_<x>`; `inline()` cho shape không dựng được |

## Bất biến

- 33 kênh desk typed (ext 9, deepseek 9, backup 4, release 4, build 3, libs 2, awake 2). Request giữ giá trị thô (`v`) ở arg mà handler cũ tự kiểm kiểu (dir, name, on, roots), tránh đổi nhánh `badInput`.
- Bảo mật: giá trị field cài extension (`GITHUB_PAT`...) và key DeepSeek không vào Debug; mask / confirm / sanitize vẫn của handler cũ. Fixture không có key thật, login có key chỉ chạy bước `sn` (không ghi).
- `deepseek` chỉ đăng ký khi `CCM_DEEPSEEK_FEATURE=1` (như cũ); thiếu handler cũ thì kênh trả `notFound`. Cần gọi `ui_api::<mod>::register` SAU `Desk::standard`.
- An toàn test: HOME / data dir tạm (`rd::world()`), `PATH` = thư mục rỗng nên không có `claude` / `codewhale` (ext chỉ tới `noCli` / `badInput`, deepseek tới `notInstalled` / `cancelled`). Host giả luôn trả `false` cho `extensions.confirm` / `deepseek.confirm` (install script không bao giờ chạy). `backup.*` host ghi / đọc file trong thư mục tạm; token preview mask thành `<id>`. `buildClean.confirm` trả 1 ở bước `sd` (clean thật không chạy; chỉ nhánh lỗi chạy bằng `s`). Libs: `rd::env_for` trỏ `libs_registry` / `osv_url` về `127.0.0.1:1` (hoặc `RD_LIBS_REGISTRY` / `RD_OSV_URL` = server giả trong `contract_libs.rs`), không gọi mạng. Awake: `CCM_E2E_AWAKE_LOG` dùng `LogPower` (không có power assertion / caffeinate thật), `CCM_E2E_POWER=ac`.
- Resp ép từ `Value`: field handler cũ có mà struct thiếu thì rơi im lặng; shape mới phải có fixture hoặc `inline()`. `kind`, `scope`, `state`, `code`, `error`, `reason`, `mode`, `severity`, `action` để `String` (tập mở).
- Không chạy được trong CI (chỉ shape trong `inline()`): install / remove / source / login thật, `ext-mcp` có CLI, `deepseek-*` thành công, `backup-apply` thành công (token đổi mỗi service), `release-verify` thành công (java / apksigner), `build-clean` xoá thật, `libs` timeout.

Kênh typed G13 `ccm:release-board`, `ccm:release-bump-plan|apply` (`ui-api/src/release_board/`): `release-board.md`.
