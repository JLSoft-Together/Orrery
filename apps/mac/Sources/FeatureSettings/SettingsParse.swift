import Foundation
import OrreryBridge

public struct TeleSteps: Sendable, Equatable {
    public var bot = false
    public var paired = false
    public var enabled = false
    public var receiving = false
    public var owner: String?
    public var lastError: String?

    public init(_ v: JSONValue?) {
        guard let v else { return }
        bot = v["configured"]?.bool ?? false
        enabled = v["enabled"]?.bool ?? false
        receiving = v["receiving"]?.bool ?? false
        if let o = v["owner"], o != .null {
            paired = true
            owner = o["name"]?.string
        }
        lastError = v["lastError"]?.string
    }
}

public struct PairedDevice: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var role: String
    public var connected: Bool
    public var platform: String

    public static func list(_ v: JSONValue?) -> [PairedDevice] {
        (v?["devices"]?.array ?? []).compactMap { d in
            guard let id = d["deviceId"]?.string else { return nil }
            return PairedDevice(
                id: id,
                name: d["alias"]?.string ?? d["name"]?.string ?? id,
                role: d["role"]?.string ?? "full",
                connected: d["state"]?.string == "connected",
                platform: d["platform"]?.string ?? ""
            )
        }
    }
}

public struct RemoteStatus: Sendable, Equatable {
    public var enabled = false
    public var listening = false
    public var relay = "off"
    public var addresses: [String] = []
    public var port: Int?
    public var error: String?

    public init(_ v: JSONValue?) {
        guard let v else { return }
        enabled = v["enabled"]?.bool ?? false
        listening = v["listening"]?.bool ?? false
        relay = v["relay"]?.string ?? "off"
        addresses = (v["addresses"]?.array ?? []).compactMap(\.string)
        port = v["port"]?.int
        error = v["error"]?.string
    }

    public var addressText: String {
        let a = addresses.joined(separator: ", ")
        guard !a.isEmpty else { return "-" }
        return port.map { "\(a) : \($0)" } ?? a
    }
}

public struct AccountEntry: Sendable, Equatable, Identifiable {
    public var id: String
    public var email: String?
    public var plan: String?
    public var loggedIn: Bool

    public static func group(_ v: JSONValue?, provider: String) -> (pick: String, rows: [AccountEntry]) {
        let g = v?[provider]
        let rows = (g?["list"]?.array ?? []).compactMap { r -> AccountEntry? in
            guard let id = r["id"]?.string else { return nil }
            return AccountEntry(id: id, email: r["email"]?.string, plan: r["plan"]?.string, loggedIn: r["loggedIn"]?.bool ?? false)
        }
        return (g?["pick"]?.string ?? "system", rows)
    }
}

public struct GitHubAccount: Sendable, Equatable, Identifiable {
    public var id: String
    public var login: String
    public var isDefault: Bool

    public static func list(_ v: JSONValue?) -> [GitHubAccount] {
        (v?["accounts"]?.array ?? []).map {
            let login = $0["login"]?.string ?? "?"
            return GitHubAccount(id: $0["id"]?.string ?? login, login: login, isDefault: $0["isDefault"]?.bool ?? false)
        }
    }
}

public struct DeviceSnapshot: Sendable, Equatable {
    public struct Item: Sendable, Equatable, Identifiable {
        public var id: String
        public var name: String
        public var state: String
    }

    public var adb: String?
    public var devices: [Item]
    public var agentInput: Bool

    public init(_ v: JSONValue?) {
        adb = v?["adb"]?.string
        agentInput = v?["agentInput"]?.bool ?? true
        devices = (v?["devices"]?.array ?? []).compactMap { d in
            guard let id = d["id"]?.string else { return nil }
            let name = d["alias"]?.string ?? d["name"]?.string ?? id
            return Item(id: id, name: name.isEmpty ? id : name, state: d["state"]?.string ?? "")
        }
    }
}

public struct AgentPlace: Sendable, Equatable, Identifiable {
    public var agent: String
    public var root: String
    public var exists: Bool
    public var id: String { agent + root }

    public static func list(_ v: JSONValue?) -> [AgentPlace] {
        (v?["places"]?.array ?? []).map {
            AgentPlace(agent: $0["agent"]?.string ?? "?", root: $0["root"]?.string ?? "-", exists: $0["exists"]?.bool ?? false)
        }
    }
}

public struct UpdateInfo: Sendable, Equatable {
    public var current: String
    public var latest: String?
    public var phase: String
    public var checked: Bool

    public init(_ v: JSONValue?) {
        current = v?["current"]?.string ?? "-"
        latest = v?["release"]?["version"]?.string
        phase = v?["phase"]?.string ?? "idle"
        checked = v?["checkedAt"]?.number != nil
    }
}

public struct CaptureInfo: Sendable, Equatable {
    public var dir: String
    public var problem: Bool

    public init(_ v: JSONValue?) {
        dir = v?["active"]?.string ?? v?["config"]?["dir"]?.string ?? "-"
        problem = v?["problem"]?.string != nil
    }
}
