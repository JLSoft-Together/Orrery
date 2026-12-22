import Foundation
import OrreryBridge

public struct WorktreeConfig: Sendable, Equatable {
    public var exists: Bool
    public var setup: [String]
    public var cleanup: [String]
    public var errors: [String]
    public var setupApproved: Bool
    public var cleanupApproved: Bool
    public var path: String
    public var suggest: [String]

    public func commands(_ kind: WorktreeKind) -> [String] { kind == .setup ? setup : cleanup }

    public func pending(_ kind: WorktreeKind) -> Bool {
        !commands(kind).isEmpty && !(kind == .setup ? setupApproved : cleanupApproved)
    }

    static func parse(_ v: JSONValue) -> WorktreeConfig {
        WorktreeConfig(
            exists: v["exists"]?.bool ?? false, setup: v["setup"]?.array?.compactMap(\.string) ?? [],
            cleanup: v["cleanup"]?.array?.compactMap(\.string) ?? [], errors: v["errors"]?.array?.compactMap(\.string) ?? [],
            setupApproved: v["setupApproved"]?.bool ?? false, cleanupApproved: v["cleanupApproved"]?.bool ?? false,
            path: v["path"]?.string ?? "", suggest: v["suggest"]?.array?.compactMap(\.string) ?? []
        )
    }
}

public struct SetupOffer: Sendable, Equatable {
    public var branch: String
    public var path: String
    public var commands: [String]
}

public struct CleanupItem: Sendable, Equatable, Identifiable {
    public var path: String
    public var root: String
    public var branch: String
    public var commands: [String]
    public var id: String { path }
}

public struct CleanupOffer: Sendable, Equatable {
    public var items: [CleanupItem]
    public var sweep: Bool

    public var withCommands: [CleanupItem] { items.filter { !$0.commands.isEmpty } }
}

public enum WorktreeScript {
    static func unsafe(_ c: Unicode.Scalar) -> Bool {
        switch c.properties.generalCategory {
        case .control, .format, .lineSeparator, .paragraphSeparator: true
        default: false
        }
    }

    public static func runnable(_ commands: [String]) -> Bool {
        !commands.isEmpty && !commands.contains { $0.unicodeScalars.contains(where: unsafe) }
    }

    public static func visible(_ command: String) -> String {
        command.unicodeScalars.map { unsafe($0) ? "\\u{\(String($0.value, radix: 16))}" : String($0) }.joined()
    }

    public static func join(_ commands: [String]) -> String {
        commands.joined(separator: " && ")
    }
}
