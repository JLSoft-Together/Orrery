# MAC-P10.5 + MAC-P10.13: Appearance + theme, Shortcuts, Update, What's new, Tips, menu bar (nửa Mac)

## Làm được
- FFI mới (file mới trong `apps/core/crates/ffi-swift/src`, không sửa core-vm; `lib.rs` chỉ thêm `mod` + `pub use`):
  - `appearance_ffi.rs`: `theme_custom_{info,seed,edit,commit_recent}`, `theme_palette_seeds`, `theme_random_{info,launch,reshuffle,hold,pick,drop}`.
  - `shortcuts_ffi.rs`: `shortcut_groups`, `shortcut_rebindable_rows`, `shortcut_set` / `_validate` / `_reset`, `shortcut_chord_from_mac`, `shortcut_match`, `shortcut_format`, `wrap_index`.
  - `update_ffi.rs`: `update_changelog`, `update_compare_semver`, `update_should_show_whats_new`, `update_is_fresh_install`, `TipsFfi`.
  - Bridge Swift: `OrreryBridge/{AppearanceBridge,ShortcutsBridge,UpdateBridge}.swift`.
- Nợ cũ: `wrap_index` thay Swift ở `OrreryUI/Focus/FocusWrap.swift` + `SelectModel.wrap`; `shortcut_match` dùng trong `KeyRouter.decide(matched:)`; `ccm.tips.enabled` đổi về `ccm.tips` (JSON TipState, migrate cờ cũ).
- Appearance (SET-026 đến 036): 22 theme = 7 card main (mist, graphite, mono, galaxy, orrery, random, custom) + 15 legacy sau nút "Xem tất cả" (nhớ `ccm.next.paletteViewAll`, tự mở khi đang dùng legacy); mode system / light / dark (`followSystem` `ccm.themeFollow`, nghe đổi giao diện hệ thống, nút bị tắt khi theme không có scheme đó); `PaletteMini`; custom builder (accent, 2 glow + autoGlow, tint, bắt đầu từ palette, reset, chip "đã chỉnh độ sáng"; recent colors); random bar (mix again, keep, pin, bỏ pin, đổi seed mỗi lần mở trừ khi held); stars (`ccm.stars`, tắt khi theme không có sao) + starsPanels; density; clearTerm; footerSys (Bool `ccm.footerSys`, nguồn `ShellChrome.sysEnabled` đã đọc); font / zoom / motion giữ nguyên. Bỏ lottie: không có starsFx.
- Shortcuts (SKEY-001 đến 007): trang Shortcuts là bảng rebind (`ChordButton`, bấm rồi nhấn phím, Esc huỷ, báo xung đột / bị giữ chỗ, đặt lại từng dòng / tất cả, chip "Đã đổi") lưu `ccm.shortcuts`; dialog `ShortcutsDialog` (5 nhóm panels / map / workspace / view / help, theo override, toggle key hints). Rebind phát `ShortcutsBridge.changed`, `MenuController` dựng lại menu từ `menuSpecJson(overridesJson:)`; `KeyMonitor` không còn kích hoạt chord mặc định của lệnh đã rebind.
- Update / What's new / Tips (UPD-001 đến 005): `UpdateDialog` (ghi chú Markdown qua `KitMarkdown`, tiến độ, lỗi, tải / bỏ qua / khởi động lại có xác nhận, dùng `UpdateModel` sẵn, không gọi server), `WhatsNewDialog` (accordion theo bản, bản hiện tại mở sẵn, mở / gập tất cả, đánh dấu `ccm.whatsNew.seen` khi đóng), `TipsModel` (3 lần chuột trong cửa sổ thì ra tip, phím tắt thật tính theo rebind, 1 lần dùng phím thì retire).
- Menu Help: Keyboard shortcuts, What's new, Check for Updates (`MenuTarget.showDialog`); dialog hiện dạng overlay trong cửa sổ Settings (`SettingsModel.open(_:)`).
- i18n: 232 key web (en + vi) từ `ui-base/i18n` chèn vào `Localizable.xcstrings` (keys.*, shortcutsV109.*, whatsNew.*, mist.palette / random / custom / settings, themeV95 / V96, update.*, tips.*; số nhiều `whatsNew.changes` tách `.one` / `.other`, bỏ dấu em dash và chấm giữa) + 4 key mới (`set.footerSys*`, `themeColor.change`, `menu.help.update`).

## File chính
- Rust: `apps/core/crates/ffi-swift/src/{appearance_ffi,shortcuts_ffi,update_ffi}.rs`, `lib.rs:4,23,33,42-55`.
- Theme: `apps/mac/Sources/OrreryUI/Theme/{ThemePicker,ThemeStore,Tokens+Settings}.swift`, `FeatureSettings/Theme/{PaletteGrid,PaletteMini,CustomThemeBuilder,RandomPaletteBar,AppearancePrefs,AppearanceIndex}.swift`, `FeatureSettings/SettingsPagesAppearance.swift`.
- Shortcuts / Update: `FeatureSettings/Shortcuts/{ShortcutsModel,ShortcutsPage,ShortcutsDialog,ChordCapture}.swift`, `FeatureSettings/Update/{UpdateDialog,WhatsNewDialog,WhatsNewModel,TipsModel}.swift`, `FeatureSettings/SettingsDialogs.swift`, `SettingsModel.swift`, `SettingsView.swift`, `SettingsPages.swift`, `Pages/SettingsPrefStore.swift` (tips).
- Menu: `AppShell/Menu/{MenuController,MenuTarget,MainMenu,KeyMonitor}.swift`, `AppShell/AppController.swift:88` (1 dòng: `ShortcutsBridge.stored()`).
- Sửa nhỏ ngoài phạm vi chính: `OrreryUI/Kit/SelectModel.swift` (1 dòng gọi `FocusWrap`), `Tests/FeatureNotifyTests/{SecurityNotifyTests,SettingsPrefsTests}.swift` (đổi theo `ShortcutsModel`, key `ccm.tips`).

## Test thật
- `cargo test --locked -j 4 -p ffi-swift --lib -- appearance_ffi shortcuts_ffi update_ffi`: 13 pass. `node scripts/mac-core.mjs` build xong, Swift binding có hàm mới.
- Swift mới: `SettingsAppearanceTests` 12, `SettingsAppearanceAXTests` 2 (walk cây AX: 22 card, id mode / density / stars / builder / random / keycapture / dialog), `SettingsShortcutsTests` 7, `SettingsUpdateDialogTests` 8, `AppShellTests/MenuShortcutsTests` 4 (rebind dời phím menu + rebuild, menu Help 3 dialog, KeyRouter `matched` / `rebound`), `SettingsPrefsTests` 13 (vẫn xanh sau đổi `ccm.tips`).
- Full `swift test` xem dòng cuối báo cáo trả lời. `lint-test-ids` 0 error; `mac-arch-check` không còn vi phạm ở file của WP (20 vi phạm có sẵn ở Rail / Workspace / Router của agent khác); `lint-ui-strings` 1 vi phạm ở `Router/Shell/FooterChips.swift:81` (agent rail, không phải WP); `lint-feedback` 2 vi phạm ở Rail / Workspace (không phải WP); `index-check` ok.
- Không chụp màn hình, không build release, không chạy app thật. Snapshot `theme-grid` x 23 chưa tạo (cần chủ nhân duyệt ảnh, C32).

## Treo / lệch spec
- Dialog (Shortcuts, What's new, Update) hiện trong cửa sổ Settings, chưa phải overlay cửa sổ chính (overlay chính ở `Router`, file dùng chung). Menu Help và gợi ý What's new lúc mở app (sau 4 giây, chỉ khi bản app đổi, bỏ qua bản fresh và `dev`) mở cửa sổ Settings kèm dialog.
- Tips: có `TipsModel` + FFI + pref, nhưng chưa có chỗ feed `mouse` / `key` từ workspace và chưa có toast hiện tip (toast thuộc agent Inbox). Cần nối khi toast xong.
- Card theme: 1 card cho mỗi theme (mist một card, đổi sáng / tối bằng mode), web có 2 card mist.
- Cặp sáng / tối của legacy theme suy từ hậu tố tên (`x-light` / `x-dark`, `light` / `dark`) trong Swift (`ThemePicker.pairKey`), chưa có hàm FFI cho cặp này (core `variant_for` chỉ biết 18 theme cũ).
- `density`, `clearTerm`, `starsPanels` mới lưu pref, chưa có consumer ở UI mac (giống nhiều pref P10.4).
- `ChordButton` viết riêng (nhận keyCode + modifier, trả token web) thay vì `KeyCapture` của OrreryUI (chỉ trả `Shortcut` hiển thị, mất keyCode). Nếu muốn gộp: thêm callback keyCode vào `KeyCapture`.
- Rebind chỉ có hiệu lực cho lệnh có `CommandId` mac (11 id trong `RegistryCommands`); lệnh khác hiện trong bảng và lưu được nhưng menu item đang tắt vì chưa có handler (như trước).
- Id `kit.row.palette-<theme>` cho card (radio swatch), chưa đối chiếu scenario `settings-palette` vì chưa có file e2e. Hai HStack trong builder / random bar cần `.accessibilityElement(children: .contain)` để id nút hiện ra trong cây AX.
- SET-024 badge KeepAwake, mục Settings `office`, `uiGeneration` vẫn không dựng (như P10.4).
- Cần duyệt ảnh native (C32) cho: Appearance (lưới, custom, random), Shortcuts (trang + dialog), What's new, Update.

## Trạng thái
| ID | Trạng thái |
|---|---|
| SET-026 | Xong: mode system / light / dark, theo hệ thống, test |
| SET-027, 028 | Xong: 22 theme, legacy sau "Xem tất cả"; chờ ảnh |
| SET-029 | Xong: `PaletteMini` |
| SET-030, 031 | Xong: builder + cờ `adjusted`; chặn tương phản do core (`build_custom_scheme`), test ink / canvas >= 4.5 |
| SET-032 | Xong: reshuffle, keep, pin, bỏ pin, đổi mỗi lần mở trừ khi held |
| SET-033 | Xong: stars + starsPanels, không lottie |
| SET-034, 035 | Xong: font / zoom / motion / density / clearTerm, stepper có sẵn |
| SET-036 | Xong: footerSys |
| UPD-001 đến 004 | Xong (dialog trong Settings), chưa có main-window overlay |
| UPD-005 | Một phần: logic + pref, chưa có toast |
| SKEY-001 đến 004 | Xong |
| SKEY-005 | Core có `mru`, mac vẫn dùng overview Ctrl+Tab hiện có |
| SKEY-006 | Xong: menu dựng lại khi rebind |
| SKEY-007 | Giữ nguyên rule terminal của `KeyRouter` |
