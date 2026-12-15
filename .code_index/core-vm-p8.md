# core-vm: P8 prompts, chat, secret, deepseek gate (WP-08.P8.2)

Port thuần từ `apps/web/src/features/{prompts,chat,secretGuard,deepseek}`. Không IO, không đồng hồ, không timer: phần async (`ChatFeed`, `findTurnAt`, `fetchLastReply`, `laterNotice`, store Pinia deepseek) thành bước pure để host / `ui-api` chạy. Palette (`parsePrefix`, `bucketOf`, scope, `matchText`) đã xong ở `search/` (`core-vm-search.md`), P8.2 không làm lại. Report: `.planning/native-ui/wp/WP-08.P8.2-report.md`.

## prompts (`apps/core/crates/core-vm/src/prompts/`)
- `model.rs`: `fits_draft(title, body, scope)` (độ dài đếm UTF-16, trim kiểu JS, ký tự điều khiển chặn), `to_prompt_error`, `auto_title`, `base_name`, `scope_matches`, `export_text(items, iso)`, `parse_import` (max 200 dòng, `prompts` rồi `items`), `looks_secret` (dùng `text::mask_secrets`), `normalize_body`, `strip_control_chars`.
- `vars.rs`: `expand_vars` một lượt (`{branch}` `{project}` `{cwd}`, giá trị rỗng = thiếu, không expand lại), `used_vars`. `legacy.rs`: `legacy_rows` (đọc `ccm.prompts` cũ, scope `global` thành `all`). `palette.rs`: `palette_rows` (gập dấu bằng `text::fold`, title trước body, local / global / project khác), `first_line`. `insert.rs`: `plan_insert` (từ chối: noPane, notAgent, busy, waiting).

## chat (`apps/core/crates/core-vm/src/chat/`)
- `model.rs`: `ChatItem` (`me ai tools files sys`, cắt text theo UTF-16 max 4000 / 8000 / 300), `parse_chat_item|items|page|poll`, `ChatLog` (items `BTreeMap` theo id), `apply_page`, `apply_items` (rev thấp hơn bị bỏ, gen lệch = `stale`), `chat_view` (files giữ tới prompt kế).
- `view.rs`: `window_of`, `top_action`, `anchor_top`, `near_bottom`, `join_root`, `split_path`, `tool_parts`, `file_totals`, hằng `CHAT_WINDOW` 60 / `CHAT_STEP` 30 / `CHAT_POLL_MS` 1500.
- `inline.rs` + `markdown.rs`: `parse_inline`, `parse_markdown`, `safe_href` (chỉ http, https, mailto). Viết tay thay regex, không HTML thô thành markup; quirk TS giữ nguyên (em `_` trong từ, code span `` `  ` ``, list tiếp dòng thụt 2+).
- `target.rs`: `ChatTarget`, `pane_chat_target` (chuỗi rỗng KHÔNG coi là thiếu, như `??`), `pick_turn`, `TurnSearch::step` (thay `findTurnAt`: max 8 trang, dừng khi cursor lặp), `last_reply`, `parse_export_reply`, `export_outcome`.
- `commit.rs`: `parse_commit_sessions` (max 2 chip mỗi commit, hash lowercase), `chip_target`, `chip_percent`, `CommitQueue` (hỏi 1 lần mỗi commit, batch 60).

## secret, deepseek
- `secret/mod.rs`: `SecretHit` chỉ giữ `masked`, `Debug` không in `masked`. `is_secret_block`, `kind_key`, `group_hits` (file theo thứ tự thấy đầu, dòng tăng dần), `without_path`, `is_empty_block` (`scanError` rỗng coi như không lỗi), `scan_notice_due` (300 ms).
- `deepseek/gate.rs`: `deepseek_blocker`, `setup_steps`, `auto_sync_after_login`, `launch_blocker(preset, status)` (chỉ preset deepseek). `status_cache.rs`: `StatusCache::plan` (TTL 60 s, cấp `cache` / `page` / `cli`, join request đang bay) / `settle` / `fail`.

## Golden
12 target, 108 case (tests `chatModelPure`, `markdownPure`, `promptsMore`, `secretGuardMore`, `gate` + test gốc của prompts): `prompt_model`, `prompt_vars`, `legacy_prompts`, `palette_prompts`, `insert_prompt`, `secret_guard`, `deepseek_gate`, `chat_model`, `chat_markdown`, `chat_turn_at`, `chat_export`, `commit_sessions`. Adapter `tests/golden_fns/{p8,p8_chat}.rs`; unit `tests/{p8_unit,p8_chat_unit}.rs`. Test mới dùng `toMatchInlineSnapshot` để ghi hết field vào `asserted`.

## Bất biến
- Không bao giờ log hoặc trả giá trị secret thật: chỉ `masked` đi qua; không thêm field giữ giá trị gốc.
- `fits_draft` và giới hạn độ dài đo bằng UTF-16 unit, không phải byte hay char.
