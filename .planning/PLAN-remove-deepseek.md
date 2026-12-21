# PLAN: gỡ hẳn DeepSeek (2026-12-22)

Chủ nhân: "Gỡ hẳn DeepSeek". Khảo sát: khoảng 390 file khớp, phần lớn là lịch sử `.planning/`.

## Quyết định (main chốt)

- **Dữ liệu cũ phải đọc được.** `core-store` giữ khả năng đọc record cũ: provider `"deepseek"` map sang `Provider::Unknown` (hoặc biến thể chung có sẵn), field `deepseek_session_id` bỏ qua khi đọc (serde default / skip), không ghi ra nữa. Không lỗi deserialize, không mất session cũ.
- **Prefs / env cũ:** key `CCM_DEEPSEEK*`, `deepseek.*` trong prefs bị bỏ qua khi đọc; không cần migrate xoá.
- **Kênh `ccm:deepseek-*` (9 kênh) và MCP tool `hand_back`:** xoá. Client không còn gọi; kênh lạ thì host trả lỗi "unknown channel" như cũ. Contract test đếm kênh / tool cập nhật số.
- **Theme token DeepSeek:** sửa nguồn `packages/mist-tokens`, sinh lại bằng `scripts/gen-theme-native.mjs`; không sửa `generated.rs` tay.
- **Golden:** case liên quan đổi qua `node scripts/golden-check.mjs --accept <module> --reason "remove DeepSeek (owner 2026-12-22)"`; xoá thư mục `deepseek_gate/` và case `offers-deepseek-only-when-enabled`.
- **Docs:** xoá `docs/deepseek-integration.md`; `docs/core-principle.md` và `CLAUDE.md` giữ số thứ tự ngoại lệ, ngoại lệ 2 ghi "rút lại 2026-12-22 (DeepSeek đã gỡ)"; `claude-code-integration.md` §11am ghi đã gỡ; `env.md` bỏ dòng `CCM_DEEPSEEK_FEATURE`.
- **Lịch sử:** `.planning/**` (trừ DECISIONS) và `docs/perf`, `docs/qa` csv giữ nguyên. `.code_index/` (không archive) sửa cho sạch.

## Gói

1. **D1 (opus), core:** core-desk (`deepseek/`, mcp tools, telegram sanitize, layouts), core-monitor (`deepseek/`, script, agents, agentprocs, tests), core-vm (`deepseek/`, workspace store, settings registry, rail_menu, golden), ui-api (`deepseek/`, channels.tsv, contract, inventory), host-core (`hand_back`, text, extra, web, config, routing tests), core-serve, core-store (đọc record cũ), core-transcript, ffi-swift, ui-base i18n + owners, mist-tokens + sinh lại, ts-gen + `packages/shared` (`gen/DeepSeek*`, orreryApi, mcpCall, types, telegram, pty), `apps/e2e-native` fixtures. Gate: cargo test core workspace, clippy, golden-check, ts-gen --check, layer-rules, `JIN_MAX_THREADS=4 node scripts/mac-core.mjs`.
2. **D2 (sonnet), client + docs:** apps/win (settings deepseek, setup_deepseek, w9 tests, i18n w9 / p10, registry), apps/mac (Settings accounts, Icon, Tokens, xcstrings, tests), apps/android `RailChip.kt`, apps/mobile `rail_chip.dart` / `common.dart`, docs, `.code_index`, `scripts/external-paths-check.mjs`. Chạy sau D1 (binding mac mới).

Chạy sau khi đợt win R1-R4 commit. Mỗi gói: review, gate, commit master (chưa push).
