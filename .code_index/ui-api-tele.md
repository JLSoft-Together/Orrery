# ui-api: domain telegram + accounts + update typed (WP-02.17d)

Khung chung, bất biến: `ui-api.md`. Cách bọc giống `ui-api-run.md`: `bind::<Req, Resp>(desk, MODULE, channel)` (ở `git/fwd.rs`) bắt handler cũ qua `core_desk::Caller::handler` TRƯỚC khi đăng ký typed đè lên cùng kênh; state / service (`Tg`, accounts `Service`, update `Core`) vẫn ở `core-desk`.

| File | Nội dung |
|---|---|
| `apps/core/crates/ui-api/src/lenient.rs` | `Lenient<T>`: giữ JSON gốc + bản typed (`typed: Option<T>`); `to_value` ưu tiên typed, không parse được thì trả JSON gốc để sanitize của handler cũ vẫn quyết; Debug luôn ẩn nội dung. `lenient_req!(Name(Type))` sinh Req 1 tham số object. `Nullable<T>` (`Absent` / `Null` / `Set`) cho field "vắng khác null" (`apiId`, `threadId`) |
| `apps/core/crates/ui-api/src/telegram/{mod,types,types_io}.rs` | 15 kênh `ccm:telegram-*`: `TelegramState` (+ route, sessionRoute, health, bigFiles, quiet, summary, stranger, members, recentStrangers), `TelegramPatch`, `TelegramUserInput`, `TelegramRouteInput`, `TelegramSessionRouteInput`, `TelegramPaneLink`, `TelegramCreateTopicInput`; kết quả `TelegramOutcome<T>` = `TelegramFailure {ok:false,error}` hoặc `T` (`TelegramStateOk`, `TelegramUserOk`, `TelegramTopicOk`, `TelegramTestOk`, `TelegramChatsOk`) |
| `apps/core/crates/ui-api/src/accounts/{mod,types}.rs` | 6 kênh `ccm:accounts-*`: `CliAccounts` / `CliAccountGroup` / `CliAccount`, `CliAccountAdded`, `CliAccountResult {ok, error?}` |
| `apps/core/crates/ui-api/src/update/{mod,types}.rs` | 9 kênh `ccm:update-*`: `UpdateState` (+ `UpdateRelease`, `UpdateAsset`, `UpdateProgress`); `update-page` / `update-reveal` trả `null` |
| `apps/core/crates/ui-api/tests/contract_{tele,accounts,update}.rs` | so JSON cũ / typed từng bước (`rd::run_pairs_host`), fixture `tests/contract/ccm_<kênh>[.fail].json` ghi bằng `UI_API_RECORD=1 cargo test -p ui-api --test contract_tele`, `inline()` cho shape không dựng được (state có owner / pairCode, discover ok, user next, topic ok, release available / downloading) |

## Bất biến

- 30 kênh desk typed (telegram 15, accounts 6, update 9). 28 kênh `ccm:remote-*` nằm ở `apps/core/crates/host-core/src/remote/mod.rs` chưa typed, chờ host-core.
- Bảo mật: `TelegramState` không có field token / apiHash (chỉ `configured`, `hasHash`); `TelegramPatch` (token, apiHash) và `TelegramUserInput` (phone, code, password) có Debug tự viết, không in nội dung; `Lenient` Debug cũng ẩn. Mask, confirm, sanitize vẫn là của handler cũ (không đụng `core-desk`).
- Test không đụng mạng / keychain thật: host giả (`HostLink` set bằng `Desk::set_host`) cho `keychain.available / seal / unseal` (bảng trong bộ nhớ, trả `sealed:<n>`), `telegram.locale`, `telegram.confirmCommand`, `update.env`; `CCM_TELEGRAM_URL_OVERRIDE=http://127.0.0.1:1` (cổng đóng); token hợp lệ không bao giờ được set trong kịch bản so (sẽ spawn `getMe`), chỉ có ca `invalid-token`, apiHash giả; `apiId` để `null` trước khi gọi `telegram-user` để chặn ở `keys` (không chạm MTProto); `CCM_UPDATE_FEED` trỏ server HTTP cục bộ phát release giả + asset 17 byte có digest; accounts chạy với `PATH` rỗng nên không có `claude` / `codex`, `accounts-add` trả `null`.
- `rd` (tests) bỏ thêm `CLAUDE_CONFIG_DIR`, `CODEX_HOME`; `env_for` đọc `RD_APP_VERSION` cho `current` của update; `mask` che `checkedAt`.
- Resp ép từ `Value`: field handler cũ có mà struct thiếu thì rơi im lặng; shape mới phải có fixture hoặc dòng `inline()`. `quiet` / `summary` / `stranger` / `level` / `error` / `phase` / `kind` để `String` (tập mở).
- Cần gọi `ui_api::{telegram,accounts,update}::register` SAU `Desk::standard` (glue ở WP sau); thiếu handler cũ thì kênh trả `notFound`.
- Merge v120: `TelegramState` + `TelegramPatch` thêm `brief` (`TelegramBrief {morning, hours: i64}`) và `templates` (`TelegramTemplate {id, label, text}`), `TelegramPaneLink` thêm `preset` / `busy`; fixture ghi lại bằng `UI_API_RECORD=1`.
- K1 (23/12): kênh add-only `ccm:telegram-check-token` (`StrArg` -> `TelegramOutcome<TelegramTestOk>` `{ok, bot}`, chỉ `getMe`, không lưu); registry 452 kênh, `contract_tele.rs` 16 dòng, `core-desk` `CHANNELS` 29.
