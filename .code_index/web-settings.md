# web-settings: Settings, Extensions, Update

Đường vào: `apps/web/src/features/settings/index.ts` (`SettingSection`, `SettingEmbed`, `entries`, `searchSettings`, `useSettingsEnv`, `flashSettingRow`, `tour*`, `capture*`, `ghAccounts`), `apps/web/src/features/extensions/index.ts`, `apps/web/src/features/update/index.ts`.

## File chính

| File | Vai trò |
|---|---|
| `apps/web/src/features/settings/components/index.ts` | đăng ký trang Settings + chỉ mục tìm |
| `apps/web/src/features/settings/components/SettingsMenu.vue` | cửa sổ Settings (11 trang, có Telegram riêng `PageTelegram.vue`); gắn `useQuietSync()` vì luôn mounted |
| `apps/web/src/features/settings/components/SettingAdvanced.vue` | fold "Nâng cao" dùng chung (Notify, General, Remote): `page` = key nhớ mở / gập, attr E2E (`data-notify-more`, `data-general-more`, `data-remote-more`) rơi vào nút, thân `data-advanced-body` |
| `apps/web/src/features/settings/lib/advancedState.ts` | nhớ mở / gập theo trang, key `ccm.settings.advanced.v1` |
| `apps/web/src/features/settings/components/SettingHint.vue` | chữ gợi ý ngắn (max ~12 từ, key `stHint.*`) + `InfoHint` giữ bản dài |
| `apps/web/src/features/settings/composables/useQuietSync.ts`, `lib/quietSync.ts` | giờ yên lặng 1 nguồn (`extras.notify.quiet`), đồng bộ sang `telegram.state.quiet`; migrate 1 lần (marker `ccm.quiet.v2`) |
| `apps/web/src/features/settings/composables/useOpenSetting.ts` | link "Chỉnh ở <trang>" (đổi trang + flash dòng) |
| `apps/web/src/core/stores/settings.ts` | setting `ccm.*` (nằm ở core) |
| `apps/web/src/core/lib/uiTypes.ts` | `SETTINGS_PAGES`, `TourId` (feature export lại) |
| `apps/web/src/features/extensions/components/ExtensionsView.vue` | cài MCP server / plugin cho Claude Code, panel Hooks |
| `apps/web/src/features/extensions/stores/extensions.ts` | state Extensions |
| `apps/web/src/features/extensions/lib/claudeHooks.ts` | hooks Claude |
| `apps/web/src/features/update/stores/update.ts`, `lib/update.ts` | cập nhật app |
| `apps/web/src/features/update/lib/changelog.ts`, `lib/tips.ts` | What's new, tip phím tắt |

## Bất biến

- Mục trùng: quiet hours = Notify (chính) + mirror sang Telegram; awake của remote nằm ở General (`AwakeSettings`, `data-remote-awake`), trang Remote chỉ có dòng tóm tắt + link; Notify có dòng tóm tắt Telegram (`telegramKinds`) + link. Telegram chỉ còn dòng tóm tắt quiet (`TelegramReport.vue`, `data-setting-row="tgQuiet"`) + nút sang Notify. `useQuietSync` chỉ instance đầu tiên (SettingsMenu) cài watcher mirror (`mirrorOwner`), instance sau chỉ trả `quiet` / `setQuiet`.
- `flashSettingRow` / `SettingsMenu.flash` tự mở fold chứa dòng cần tìm (`foldToggleOf`).
- Trang Telegram (`page: 'telegram'`, cần env `telegram`; không còn là legacy của notify): entry tìm từng mục `tgToken`, `tgPair`, `tgGroup`, `tgTopicsAll`, `tgReceive`, `tgQuiet`, `tgDigest`, `tgSummary`, `tgBigFiles`, `tgMembers`, `tgStranger` (id = `data-setting-row`). `foldToggleOf` mở cả tab đang ẩn: panel `data-setting-tab="<bar>:<value>"`, thanh tab `data-setting-tabbar="<bar>"` (nút `data-value`); `SettingsMenu.flash` lặp max 3 lần (tab rồi fold Nâng cao).
- Telegram UI (`features/telegram/components`): `TelegramSettings.vue` vỏ (overview, tab connect / topics / receive / report, note) + `provideTelegramPanel` (note, setFail, patch, test, đồng hồ health) + `provideTopicMap` (`useTopicMap.ts` dữ liệu topic, `useTopicTree.ts` cây + kéo thả, dùng chung qua inject). Wizard tab connect: `TelegramSetup.vue` -> `TelegramTokenStep` (dán token đúng dạng là tự lưu), `TelegramPairStep` (link `?start=` + QR lib `qrcode`), `TelegramGroupStep` (link `?startgroup=` + quét lại khi cửa sổ focus lại), nút `data-telegram-topics-all` (`topicsForAll`: topic gợi ý thì nối, không có thì tạo mới). Mục ít dùng ở `TelegramAdvanced.vue` (`SettingAdvanced page="telegram"`, `data-telegram-more`).

- Cài / gỡ MCP / plugin chỉ sau native confirm, chỉ qua CLI `claude` (docs §11r).
- Trang Settings riêng của feature khác (`SettingsRemote`, `SettingsDisk`, `SettingsDeepSeek`...) nằm trong feature đó, đăng ký ở `components/index.ts`.
- Token GitHub chỉ nhập một lần, niêm phong bằng keychain OS, không gửi lại trang.

## Liên kết

- Phía desktop: `core-desk.md` (`extensions/`, `claude_hooks/`, `github/`, `update/`, `backup/`). Phát hành: `shell.md`. Plan: `.planning/PLAN-v28-*.md`, `PLAN-v58-github-accounts.md`. E2E: `extensions`, `github-accounts`, `whats-new`, `v27`.
- 2026-11-23 WP-112b: Quick Setup không còn modal. `lib/setupChecklist.ts` (store `setupChecklist`: trạng thái notify / toast / sound / statusLine / hooks / folder, `pendingSetup`, chip ẩn qua `ccm.setupChip.hidden`, `ccm.setupDone` cũ coi như đã ẩn), `components/SetupChecklist.vue` (đầu trang General, `data-setup-row`), chip nhắc ở `WorkspaceFooter.vue`. `OnboardingTour.vue` tour workspace chờ `workspace.tabs.length > 0`. E2E: `v112b-first-run`.
