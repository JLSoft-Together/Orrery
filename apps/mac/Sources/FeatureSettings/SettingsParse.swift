import Foundation
import OrreryBridge

public struct PairedDevice: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var role: String
    public var connected: Bool
    public var platform: String
    public var revoking = false
    public var model: String?
    public var push = "none"
    public var pushOn = false
    public var pushContent = false
    public var pushContentReady = false
    public var pushContentPhone = false
    public var pushContentBlocked = false

    public var hasPush: Bool { !push.isEmpty && push != "none" }
    public var contentShown: Bool { pushContentPhone && !pushContentBlocked }
    public var contentSwitchable: Bool { pushContentPhone && pushContentReady }
    public var confirmName: String {
        "\(name) (\([model, String(id.suffix(4))].compactMap { $0 }.joined(separator: ", ")))"
    }

    public static func list(_ v: JSONValue?) -> [PairedDevice] {
        (v?["devices"]?.array ?? []).compactMap { d in
            guard let id = d["deviceId"]?.string else { return nil }
            let name = [d["alias"]?.string, d["name"]?.string].compactMap { $0 }.first { !$0.isEmpty }
            return PairedDevice(
                id: id,
                name: name ?? id,
                role: d["role"]?.string ?? "full",
                connected: d["state"]?.string == "connected",
                platform: d["platform"]?.string ?? "",
                revoking: d["revoking"]?.bool ?? false,
                model: d["model"]?.string.flatMap { $0.isEmpty ? nil : $0 },
                push: d["push"]?.string ?? "none",
                pushOn: d["pushOn"]?.bool ?? false,
                pushContent: d["pushContent"]?.bool ?? false,
                pushContentReady: d["pushContentReady"]?.bool ?? false,
                pushContentPhone: d["pushContentPhone"]?.bool ?? false,
                pushContentBlocked: d["pushContentBlocked"]?.bool ?? false
            )
        }
    }

    public var phoneRole: PhoneRole { PhoneRole(rawValue: role) ?? .view }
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
