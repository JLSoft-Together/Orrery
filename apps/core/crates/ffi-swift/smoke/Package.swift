// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "OrreryFFISmoke",
    platforms: [.macOS(.v15)],
    targets: [
        .binaryTarget(name: "OrreryCore", path: "Frameworks/OrreryCore.xcframework"),
        .target(
            name: "OrreryFFI",
            dependencies: ["OrreryCore"],
            path: "Sources/OrreryFFI",
            swiftSettings: [.swiftLanguageMode(.v5)],
            linkerSettings: [
                .linkedFramework("Security"),
                .linkedFramework("SystemConfiguration"),
                .linkedFramework("CoreFoundation"),
                .linkedFramework("CoreServices"),
                .linkedFramework("AppKit"),
                .linkedLibrary("iconv"),
                .linkedLibrary("resolv"),
            ]
        ),
        .testTarget(name: "SmokeTests", dependencies: ["OrreryFFI"], path: "Tests/SmokeTests"),
    ]
)
