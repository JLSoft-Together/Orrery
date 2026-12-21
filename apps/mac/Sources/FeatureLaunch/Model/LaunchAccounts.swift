import Foundation
import OrreryBridge

public struct LaunchAccountChoice: Equatable, Sendable, Identifiable {
    public var id: String
    public var label: String

    public init(id: String, label: String) {
        self.id = id
        self.label = label
    }
}

public struct LaunchAccounts: Equatable, Sendable {
    public var choices: [String: [LaunchAccountChoice]]
    public var picks: [String: String]

    public static let empty = LaunchAccounts(choices: [:], picks: [:])

    public init(choices: [String: [LaunchAccountChoice]], picks: [String: String]) {
        self.choices = choices
        self.picks = picks
    }

    public static func parse(_ value: JSONValue) -> LaunchAccounts {
        var choices: [String: [LaunchAccountChoice]] = [:]
        var picks: [String: String] = [:]
        for provider in ["claude", "codex"] {
            guard let group = value[provider] else { continue }
            var list: [LaunchAccountChoice] = []
            if case .array(let rows)? = group["list"] {
                for row in rows {
                    guard case .bool(true)? = row["loggedIn"], let id = row["id"]?.string, !id.isEmpty else { continue }
                    let email = row["email"]?.string.flatMap { $0.isEmpty ? nil : $0 }
                    list.append(LaunchAccountChoice(id: id, label: email ?? id))
                }
            }
            choices[provider] = list
            if let pick = group["pick"]?.string { picks[provider] = pick }
        }
        return LaunchAccounts(choices: choices, picks: picks)
    }

    public static func isFailure(_ reply: Result<JSONValue, ChannelError>) -> Bool {
        switch reply {
        case .failure: return true
        case .success(let v):
            if case .bool(false)? = v["ok"] { return true }
            return false
        }
    }
}
