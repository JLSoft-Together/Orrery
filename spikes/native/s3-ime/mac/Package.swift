// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "s3-ime-mac",
    platforms: [.macOS(.v15)],
    dependencies: [
        .package(url: "https://github.com/migueldeicaza/SwiftTerm", from: "1.2.0")
    ],
    targets: [
        .target(name: "ImeKit", dependencies: [.product(name: "SwiftTerm", package: "SwiftTerm")], swiftSettings: [.swiftLanguageMode(.v5)]),
        .executableTarget(name: "s3-ime-app", dependencies: ["ImeKit", .product(name: "SwiftTerm", package: "SwiftTerm")], swiftSettings: [.swiftLanguageMode(.v5)]),
        .testTarget(name: "ImeTests", dependencies: ["ImeKit", .product(name: "SwiftTerm", package: "SwiftTerm")], swiftSettings: [.swiftLanguageMode(.v5)]),
    ]
)
