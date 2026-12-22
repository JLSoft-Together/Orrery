import Foundation
@preconcurrency import OrreryFFI

public protocol ShareBackend: Sendable {
    func isOn() -> Bool
    func set(_ on: Bool) -> Bool
}

public struct FfiShareBackend: ShareBackend {
    let handle: CoreHandle

    public func isOn() -> Bool { handle.shareOn() }
    public func set(_ on: Bool) -> Bool { handle.shareSet(on: on) }
}

extension CoreHost {
    public var shareBackend: any ShareBackend { FfiShareBackend(handle: handle) }
}

public enum ShareMask {
    public static func text(_ value: String) -> String { shareMaskText(text: value) }
}

public struct AccountExpiry: Sendable, Equatable, Decodable {
    public var unit: String
    public var value: Int

    public init(unit: String, value: Int) {
        self.unit = unit
        self.value = value
    }
}

public struct AccountChipRow: Sendable, Equatable, Decodable, Identifiable {
    public var id: String
    public var email: String?
    public var loggedIn: Bool
    public var checked: Bool
    public var expiry: AccountExpiry?
}

public struct AccountChipLabel: Sendable, Equatable, Decodable {
    public var kind: String
    public var email: String?
}

public struct AccountChipMenu: Sendable, Equatable, Decodable, Identifiable {
    public var provider: String
    public var visible: Bool
    public var label: AccountChipLabel
    public var autoRow: Bool?
    public var rows: [AccountChipRow]
    public var id: String { provider }
}

public enum AccountChips {
    public static func menus(list: JSONValue, now: Date = Date()) -> [AccountChipMenu] {
        guard let out = try? accountsChipMenusJson(listReplyJson: list.jsonText, nowMs: now.timeIntervalSince1970 * 1000) else { return [] }
        return JSONValue.parse(out)?.decode([AccountChipMenu].self) ?? []
    }

    public static let autoId = "auto"
}
