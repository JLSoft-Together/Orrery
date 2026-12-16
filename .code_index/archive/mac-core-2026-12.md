# mac-core (dòng dời, 2026-12)

- `apps/mac/Package.swift`: `binaryTarget OrreryCore` (`Frameworks/OrreryCore.xcframework`) + target `OrreryFFI` (`Sources/OrreryFFI/OrreryCore.swift` sinh, Swift 5 mode, link Security / SystemConfiguration / CoreServices / AppKit / iconv / resolv). `OrreryBridge` và `AppShell` phụ thuộc `OrreryFFI`; 2 thư mục sinh trong `.gitignore`.
- `project.yml`: `options.preGenCommand` (xcframework phải có trước khi SwiftPM nạp package), scheme `build.preActions` + `preBuildScripts` chạy `node scripts/mac-core.mjs --xcode` (stamp, lần 2 < 300 ms), `postBuildScripts` `--copy-bins` chép `orrery-core` + `orrery-bridge` debug vào `Contents/MacOS` (bỏ chép khi file đích mới hơn, `sameFile`).
