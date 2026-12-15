# web-next: UI next gen "Sương kính" (v102+)

Đường vào: `apps/web/src/App.vue` nạp `NextShell`, `ExplorerDrawer` trực tiếp; `apps/web/src/features/next/index.ts` chỉ export lib bảng màu. UI duy nhất từ 2026-12-15: classic (AppHeader, WorkspaceFooter, NextInvite, key `ccm.uiGeneration` / `ccm.uiMigration`) đã xoá, root luôn `data-ui="next"` (CSS `:root[data-ui='next']` vẫn dựa vào attr này, `index.html` + store `uiGen` luôn đặt).

## File chính

| File | Vai trò |
|---|---|
| `apps/web/src/features/next/components/NextShell.vue` | khung: rail, canvas, header |
| `apps/web/src/features/next/components/rail/LiveRail.vue` | rail sống (264 / 248 / 56 px hoặc overlay); hàng đầu = ô lọc session (debounce 80 ms, Esc xoá, Ctrl+F, ArrowDown vào list) + nút "Nhóm" (GlassMenu, `uigen.railGroup`) + nút `+` |
| `apps/web/src/features/next/components/rail/RailSearchPop.vue` | rail thu gọn: kính lúp + popover lọc, chọn là mở session |
| `apps/web/src/features/next/components/canvas/useNextLayout.ts` | layout menu, drop compass, split hint |
| `apps/web/src/features/next/lib/railLive.ts` | model rail theo trạng thái session; `filterRows` / `foldText` (lọc không dấu theo tên, project, nhánh) |
| `apps/web/src/features/next/lib/customTheme.ts` | bảng màu Tự chọn (8 card) |
| `apps/web/src/features/next/tokens.css` | token glass (import ở `main.ts`) |
| `apps/web/src/features/next/stores/uiGen.ts` | store UI next: palette, scheme, motion, custom / random, rail, explorer, font mặc định Manrope / JetBrains Mono |
| `packages/mist-tokens` | token màu dùng chung với PWA |

## Bất biến

- Blur chỉ dưới `:root[data-ui='next']` và chỉ trên chrome / lớp nổi (`.glass`, `.glass-pop`, `.glass-side`); pane terminal, list dài, nội dung không blur; không animate blur / layout. Từ 23/11 luôn panel đặc: `uiGen` đặt `data-glass='reduced'` cố định, `startNext` / `pickNext` (index.html) trả `glass: 'reduced'`; bỏ công tắc Giảm trong suốt + key `ccm.next.reduceGlass` (resize nhiều lần làm cửa sổ phủ mờ, đứng). Bỏ luôn slider Độ trong kính (`clarity`) ở theme tự tạo; field `clarity` vẫn giữ trong `CustomThemeConfig` để đọc dữ liệu cũ.
- 5 palette + Ngẫu nhiên + Tự chọn, light / dark, motion full / reduced / off.
- Chip dòng rail (`components/rail/RailRowItem.vue`): đang chạy thì hiện tool + tóm tắt (`lib/rowText.ts::chipHead`, `toolLine`, `clipText` 40 ký tự) thay chữ trạng thái; `LiveRail.vue::extrasOf` ghép `currentTool` + `currentToolSummary` (v115 G2).
- Phụ thuộc vòng: next -> workspace, next -> rail; workspace / rail import ngược `lib/next/*`.
- Test đọc file ngoài feature bằng đường tương đối (`apps/web/src/features/next/palettes.test.ts`, `apps/web/src/features/next/lib/mau.test.ts`): dời cây thì đếm lại `../`.

- Chip CLI cũ (`components/CliVersionChip.vue`, `stores/cliVersions.ts::outdated`, `lib/cliVersion.ts::cliRows` có `outdated` / `newer`): chỉ hiện khi CLI cài cũ hơn `VERIFIED_CLI`; mới hơn thì không báo (bug 09/12).

## Liên kết

- i18n: `apps/web/src/features/next/i18n/`. Plan: `.planning/PLAN-v102-mist-redesign.md`, `SPEC-v102-mist-ui.md`, `DECISION-v108-colors.md`. E2E: `v102-next`, `v109-themes-all` (helper `ui-gen.cjs` chỉ còn `uiGenScript({palette, motion})`). Style: `docs/visual-style.md`.
