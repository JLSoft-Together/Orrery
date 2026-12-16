# mac i18n host (WP-04.7)

- `ffi-swift/src/i18n.rs`: `i18n_t(locale, key, args_json) -> String` (`host_t`; `n` / `count` số nguyên thành plural). Binding sinh bởi `node scripts/mac-core.mjs`.
- `OrreryBridge/HostText.swift`: `HostText.t(locale:key:args:)` gọi `i18nT`. `OrreryUI/L10n/HostL10n.swift`: `HostL10n.t(key, args)` có cache theo `locale|key|args`, xoá khi `L.language` đổi (`L.swift` setter gọi `HostL10n.invalidate()`); `resolver` thay được trong test.
- `apps/mac/App/{en,vi}.lproj/InfoPlist.strings`: `CFBundleDisplayName`, `CFBundleName` (Info plist chưa có khoá `NS*UsageDescription`).
- Test: `Tests/OrreryUITests/HostL10nTests.swift` (`swift test --filter HostL10nTests`).
- Phía Rust: `host-core-i18n.md`.
