// swift-tools-version: 6.0
import Foundation
import PackageDescription

let strict: [SwiftSetting] = [.enableUpcomingFeature("ExistentialAny")]
let e2eOn = ProcessInfo.processInfo.environment["ORRERY_E2E"] == "1"
let e2eFlag: [SwiftSetting] = e2eOn ? [.define("ORRERY_E2E")] : [.define("ORRERY_E2E", .when(configuration: .debug))]

let package = Package(
    name: "OrreryKit",
    defaultLocalization: "en",
    platforms: [.macOS(.v15)],
    products: [
        .library(name: "AppShell", targets: ["AppShell"]),
        .library(name: "OrreryBridge", targets: ["OrreryBridge"]),
        .library(name: "E2EBridge", targets: ["E2EBridge"]),
    ],
    dependencies: [
        .package(url: "https://github.com/migueldeicaza/SwiftTerm", exact: "1.99.6"),
        .package(url: "https://github.com/pointfreeco/swift-snapshot-testing", exact: "1.19.7"),
    ],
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
        .target(name: "OrreryBridge", dependencies: ["OrreryFFI"], swiftSettings: strict),
        .target(
            name: "OrreryUI",
            dependencies: ["OrreryBridge"],
            resources: [.process("Resources")],
            swiftSettings: strict
        ),
        .target(name: "FeatureRail", dependencies: ["OrreryUI", "OrreryBridge"], swiftSettings: strict),
        .target(name: "FeatureWorkspace", dependencies: ["OrreryUI", "OrreryBridge"], swiftSettings: strict),
        .target(name: "FeatureInbox", dependencies: ["OrreryUI", "OrreryBridge"], swiftSettings: strict),
        .target(name: "FeatureLaunch", dependencies: ["OrreryUI", "OrreryBridge"], swiftSettings: strict),
        .target(name: "FeatureGit", dependencies: ["OrreryUI", "OrreryBridge"], swiftSettings: strict),
        .target(name: "FeatureFiles", dependencies: ["OrreryUI", "OrreryBridge"], swiftSettings: strict),
        .target(name: "FeatureSettings", dependencies: ["OrreryUI", "OrreryBridge"], swiftSettings: strict),
        .target(name: "FeatureNotify", dependencies: ["OrreryUI", "OrreryBridge"], swiftSettings: strict + e2eFlag),
        .target(name: "FeatureOrbit", dependencies: ["OrreryUI", "OrreryBridge"], swiftSettings: strict),
        .target(name: "FeatureUsage", dependencies: ["OrreryUI", "OrreryBridge"], swiftSettings: strict),
        .target(name: "FeatureAgentTools", dependencies: ["OrreryUI", "OrreryBridge"], swiftSettings: strict),
        .target(name: "FeaturePalette", dependencies: ["OrreryUI", "OrreryBridge"], swiftSettings: strict),
        .target(name: "FeatureDisk", dependencies: ["OrreryUI", "OrreryBridge"], swiftSettings: strict),
        .target(name: "FeatureRun", dependencies: ["OrreryUI", "OrreryBridge"], swiftSettings: strict),
        .target(
            name: "FeatureTerminal",
            dependencies: ["OrreryUI", "OrreryBridge", .product(name: "SwiftTerm", package: "SwiftTerm")],
            swiftSettings: strict
        ),
        .target(
            name: "Router",
            dependencies: [
                "OrreryUI", "OrreryBridge", "FeatureRail", "FeatureWorkspace", "FeatureTerminal", "FeatureInbox", "FeatureLaunch",
                "FeatureGit", "FeatureFiles", "FeatureSettings", "FeatureNotify", "FeatureOrbit", "FeatureUsage",
                "FeatureRun", "FeatureDisk", "FeatureAgentTools", "FeaturePalette",
            ],
            swiftSettings: strict
        ),
        .target(name: "E2EBridge", dependencies: ["OrreryBridge", "OrreryFFI"], swiftSettings: strict),
        .target(name: "AppShell", dependencies: ["Router", "OrreryUI", "OrreryBridge", "OrreryFFI", "FeatureSettings", "FeatureNotify", "FeatureOrbit", "E2EBridge"], swiftSettings: strict + e2eFlag),
        .testTarget(name: "AppShellTests", dependencies: ["AppShell", "OrreryUI", "Router", "FeatureNotify", "FeatureWorkspace", "FeatureFiles", "FeatureInbox", "FeatureUsage", "FeatureDisk", "FeatureTerminal", "OrreryBridge", "OrreryFFI"], swiftSettings: strict + e2eFlag),
        .testTarget(
            name: "OrreryBridgeTests",
            dependencies: ["OrreryBridge", "OrreryFFI"],
            resources: [.copy("Fixtures")],
            swiftSettings: strict
        ),
        .testTarget(name: "E2EBridgeTests", dependencies: ["E2EBridge", "OrreryBridge", "OrreryFFI"], swiftSettings: strict),
        .testTarget(name: "OrreryUITests", dependencies: ["OrreryUI", "OrreryBridge"], swiftSettings: strict),
        .testTarget(name: "FeatureRailTests", dependencies: ["FeatureRail", "OrreryBridge"], swiftSettings: strict),
        .testTarget(name: "FeatureWorkspaceTests", dependencies: ["FeatureWorkspace", "OrreryBridge"], swiftSettings: strict),
        .testTarget(name: "FeatureInboxTests", dependencies: ["FeatureInbox", "OrreryBridge"], swiftSettings: strict),
        .testTarget(name: "FeatureLaunchTests", dependencies: ["FeatureLaunch", "OrreryBridge"], swiftSettings: strict),
        .testTarget(name: "FeatureTerminalTests", dependencies: ["FeatureTerminal", "OrreryBridge"], swiftSettings: strict),
        .testTarget(
            name: "FeatureGitTests",
            dependencies: ["FeatureGit", "OrreryBridge", "OrreryUI", .product(name: "SnapshotTesting", package: "swift-snapshot-testing")],
            exclude: ["__Snapshots__"],
            swiftSettings: strict
        ),
        .testTarget(name: "FeatureFilesTests", dependencies: ["FeatureFiles", "OrreryBridge", "OrreryUI", .product(name: "SnapshotTesting", package: "swift-snapshot-testing")], exclude: ["__Snapshots__"], swiftSettings: strict),
        .testTarget(name: "FeatureNotifyTests", dependencies: ["FeatureNotify", "FeatureSettings", "OrreryBridge", "OrreryUI"], swiftSettings: strict),
        .testTarget(name: "FeatureOrbitTests", dependencies: ["FeatureOrbit", "FeatureRail", "OrreryBridge", "OrreryUI"], swiftSettings: strict),
        .testTarget(name: "FeatureUsageTests", dependencies: ["FeatureUsage", "OrreryBridge"], swiftSettings: strict),
        .testTarget(name: "FeatureAgentToolsTests", dependencies: ["FeatureAgentTools", "OrreryBridge"], swiftSettings: strict),
        .testTarget(name: "FeaturePaletteTests", dependencies: ["FeaturePalette", "OrreryBridge", "OrreryUI"], swiftSettings: strict),
        .testTarget(name: "FeatureDiskTests", dependencies: ["FeatureDisk", "OrreryBridge"], swiftSettings: strict),
        .testTarget(name: "FeatureRunTests", dependencies: ["FeatureRun", "OrreryBridge"], swiftSettings: strict),
        .testTarget(
            name: "SceneSnapshotTests",
            dependencies: [
                "OrreryUI", "OrreryBridge", "FeatureSettings", "FeatureRun", "FeatureDisk", "FeatureAgentTools", "FeaturePalette", "FeatureGit",
                "FeatureInbox", "FeatureOrbit", "FeatureRail", "FeatureUsage", "FeatureWorkspace",
                "FeatureFiles", "FeatureTerminal", "FeatureLaunch", .product(name: "SwiftTerm", package: "SwiftTerm"),
                .product(name: "SnapshotTesting", package: "swift-snapshot-testing"),
            ],
            exclude: ["baseline"],
            swiftSettings: strict
        ),
        .testTarget(
            name: "OrreryUISnapshotTests",
            dependencies: ["OrreryUI", "OrreryBridge", .product(name: "SnapshotTesting", package: "swift-snapshot-testing")],
            exclude: ["__Snapshots__"],
            swiftSettings: strict
        ),
    ]
)
