// swift-tools-version: 6.0
import PackageDescription

let strict: [SwiftSetting] = [.enableUpcomingFeature("ExistentialAny")]

let package = Package(
    name: "OrreryKit",
    defaultLocalization: "en",
    platforms: [.macOS(.v15)],
    products: [
        .library(name: "AppShell", targets: ["AppShell"]),
        .library(name: "OrreryBridge", targets: ["OrreryBridge"]),
    ],
    dependencies: [
        .package(url: "https://github.com/migueldeicaza/SwiftTerm", exact: "1.99.6"),
    ],
    targets: [
        .target(name: "OrreryBridge", swiftSettings: strict),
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
        .target(
            name: "FeatureTerminal",
            dependencies: ["OrreryUI", "OrreryBridge", .product(name: "SwiftTerm", package: "SwiftTerm")],
            swiftSettings: strict
        ),
        .target(
            name: "Router",
            dependencies: ["OrreryUI", "OrreryBridge", "FeatureRail", "FeatureWorkspace", "FeatureTerminal", "FeatureInbox", "FeatureLaunch"],
            swiftSettings: strict
        ),
        .target(name: "AppShell", dependencies: ["Router", "OrreryUI", "OrreryBridge"], swiftSettings: strict),
        .testTarget(
            name: "OrreryBridgeTests",
            dependencies: ["OrreryBridge"],
            resources: [.copy("Fixtures")],
            swiftSettings: strict
        ),
        .testTarget(name: "OrreryUITests", dependencies: ["OrreryUI", "OrreryBridge"], swiftSettings: strict),
        .testTarget(name: "FeatureRailTests", dependencies: ["FeatureRail", "OrreryBridge"], swiftSettings: strict),
        .testTarget(name: "FeatureWorkspaceTests", dependencies: ["FeatureWorkspace", "OrreryBridge"], swiftSettings: strict),
        .testTarget(name: "FeatureInboxTests", dependencies: ["FeatureInbox", "OrreryBridge"], swiftSettings: strict),
        .testTarget(name: "FeatureLaunchTests", dependencies: ["FeatureLaunch", "OrreryBridge"], swiftSettings: strict),
        .testTarget(name: "FeatureTerminalTests", dependencies: ["FeatureTerminal"], swiftSettings: strict),
    ]
)
