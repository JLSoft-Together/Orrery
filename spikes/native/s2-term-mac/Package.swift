// swift-tools-version: 6.0
import PackageDescription

let link: [LinkerSetting] = [.unsafeFlags(["-L", "rust/target/release", "-ls2ffi"])]

let package = Package(
    name: "s2-term-mac",
    platforms: [.macOS(.v15)],
    dependencies: [
        .package(url: "https://github.com/migueldeicaza/SwiftTerm", from: "1.2.0")
    ],
    targets: [
        .target(name: "COrrery"),
        .target(name: "s2ffiFFI"),
        .target(name: "S2FFI", dependencies: ["s2ffiFFI"], swiftSettings: [.swiftLanguageMode(.v5)]),
        .target(name: "S2Core", dependencies: ["COrrery", "S2FFI", .product(name: "SwiftTerm", package: "SwiftTerm")], swiftSettings: [.swiftLanguageMode(.v5)]),
        .executableTarget(name: "s2-bench", dependencies: ["S2Core"], swiftSettings: [.swiftLanguageMode(.v5)], linkerSettings: link),
        .executableTarget(name: "s2-app", dependencies: ["S2Core"], swiftSettings: [.swiftLanguageMode(.v5)], linkerSettings: link),
    ]
)
