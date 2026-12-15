# WP MC-A1 - core/theme + core/kit (design system)

## Kết quả
- `core/theme`: tokens đầy đủ, màu light/dark giữ nguyên bản đã khớp `orrery_colors.dart`. Thêm typography (`OrreryType`), spacing (`OrrerySpacing`), shape (thêm `sheet`, `pill`), motion (tween + spring spec, `reduced` đọc từ ANIMATOR_DURATION_SCALE).
- `OrreryTheme(darkTheme: Boolean)` mới; bản `ThemeChoice` cũ vẫn còn, gọi vào bản mới. Truy cập qua `Orrery.colors / shape / spacing / type / motion`.
- `core/kit`: button (Primary, Secondary, Ghost, Danger; loading, disabled), icon button, card, SectionLabel, chip (10 tone), StatusBadge, RailChip + AgentTile, FilterChip, Segmented, Shimmer + skeleton, EmptyState / ErrorState / ErrorRetry / LoadingState, NoticeCard, OrreryBanner, ConnectionBanner, LinkPill / LinkChip, bottom sheet, dialog, ConfirmDialog, toast host, PulseDot, shake, FadeIn, quietSize, OrbitMark, NameDialog, ExpandableText, ListRow, TopBar, TextField, SearchField, UiState + StateHost, rememberCountdown.
- Strings mới: `values/strings_kit.xml` + `values-vi/strings_kit.xml` (5 key).

## Test
- `KitBehaviorTest` (12 test), `DesignSystemRulesTest` (Konsist: không `Color(0x`, không `FontFamily(` trong `feature/**`), 11 ảnh Roborazzi trong `app/src/test/screenshots`.
- Robolectric dùng sdk 35 (sdk 36 cần Java 21, máy đang Java 17).
- `:app:testDebugUnitTest`, `:app:verifyRoborazziDebug`, `:app:assembleDebug` xanh.

## Chưa verify
- Chỉ xem 5 ảnh bằng mắt, ảnh list / states / skeleton chưa xem.
- Dialog / bottom sheet dạng window chưa có test, chỉ có `OrreryDialogContent` trong ảnh.
- Haptic của `shake` và hành vi reduce motion trên máy thật.
