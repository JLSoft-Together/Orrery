import Foundation
import OrreryBridge

public struct AdbDevice: Sendable, Equatable {
    public var id: String
    public var state: String
    public var transport: String
    public var model: String?
    public var product: String?
    public var name: String
    public var online: Bool
    public var alias: String?
    public var screenOff: Bool

    public init(id: String, state: String = "ready", transport: String = "usb", model: String? = nil, product: String? = nil, name: String = "", online: Bool = true, alias: String? = nil, screenOff: Bool = false) {
        self.id = id
        self.state = state
        self.transport = transport
        self.model = model
        self.product = product
        self.name = name.isEmpty ? id : name
        self.online = online
        self.alias = alias
        self.screenOff = screenOff
    }

    init(_ v: JSONValue) {
        self.init(id: v.text("id"), state: v.text("state"), transport: v.text("transport"), model: v.opt("model"), product: v.opt("product"), name: v.text("name"), online: v.flag("online"), alias: v.opt("alias"), screenOff: v.flag("screenOff"))
    }

    public var isEmulator: Bool { transport == "emulator" || id.hasPrefix("emulator-") }
}

public struct AvdInfo: Sendable, Equatable {
    public var name: String
    public var displayName: String
    public var api: Int?
    public var abi: String?
    public var device: String?
    public var serial: String?

    public init(name: String, displayName: String = "", api: Int? = nil, abi: String? = nil, device: String? = nil, serial: String? = nil) {
        self.name = name
        self.displayName = displayName.isEmpty ? name : displayName
        self.api = api
        self.abi = abi
        self.device = device
        self.serial = serial
    }

    init(_ v: JSONValue) {
        self.init(name: v.text("name"), displayName: v.text("displayName"), api: v.optNum("api").map(ToolInt.safe), abi: v.opt("abi"), device: v.opt("device"), serial: v.opt("serial"))
    }
}

public struct RemoteDevice: Sendable, Equatable {
    public var deviceId: String
    public var name: String
    public var state: String
    public var model: String?
    public var os: String?
    public var adbSerialHash: String?

    public init(deviceId: String, name: String, state: String = "connected", model: String? = nil, os: String? = nil, adbSerialHash: String? = nil) {
        self.deviceId = deviceId
        self.name = name
        self.state = state
        self.model = model
        self.os = os
        self.adbSerialHash = adbSerialHash
    }
}

public struct DevSnapshot: Sendable, Equatable {
    public var adb: String?
    public var devices: [AdbDevice]
    public var autoConnect: Bool

    public init(adb: String? = nil, devices: [AdbDevice] = [], autoConnect: Bool = false) {
        self.adb = adb
        self.devices = devices
        self.autoConnect = autoConnect
    }
}

public struct DevResult: Error, Sendable, Equatable {
    public var ok: Bool
    public var detail: String?
    public var error: String?

    public var failureText: String? { ok ? nil : (error ?? detail) }
}

public enum AvdMode: String, Sendable {
    case normal, cold, wipe
}

public enum DevicesDTO {
    public static func snapshot(_ v: JSONValue) -> DevSnapshot {
        DevSnapshot(adb: v.opt("adb"), devices: v.objects("devices").map(AdbDevice.init), autoConnect: v.flag("autoConnect"))
    }

    public static func event(_ v: JSONValue) -> [AdbDevice]? {
        v["type"]?.string == "devices" ? snapshot(v).devices : nil
    }

    public static func avds(_ v: JSONValue) -> Result<[AvdInfo], ChannelError> {
        guard v["ok"]?.bool == true else { return .failure(.failed(v.opt("error") ?? "failed")) }
        return .success(v.objects("avds").filter { $0["name"]?.string != nil }.map(AvdInfo.init))
    }

    public static func result(_ v: JSONValue) -> DevResult {
        DevResult(ok: v.flag("ok"), detail: v.opt("detail"), error: v.opt("error"))
    }

    public static func avdStartArgs(_ name: String, _ mode: AvdMode) -> [JSONValue] { [.string(name), .string(mode.rawValue)] }
    public static func avdStopArgs(_ name: String) -> [JSONValue] { [.string(name)] }
    public static func aliasArgs(_ id: String, _ alias: String) -> [JSONValue] {
        let t = alias.trimmingCharacters(in: .whitespacesAndNewlines)
        return [.string(id), t.isEmpty ? .null : .string(String(t.prefix(maxAlias)))]
    }

    public static let maxAlias = 64
    public static func connectArgs(_ address: String) -> [JSONValue] { [.string(address)] }
    public static func pairArgs(_ address: String, _ code: String) -> [JSONValue] { [.string(address), .string(code)] }
}

public enum WifiPairInput: Sendable, Equatable {
    case empty
    case invalidAddress
    case invalidCode
    case connect(address: String)
    case pair(address: String, code: String)

    public static func validCode(_ code: String) -> Bool {
        code.count == 6 && code.allSatisfy { $0.isASCII && $0.isNumber }
    }

    public static func validAddress(_ address: String) -> Bool {
        guard let c = address.lastIndex(of: ":") else { return false }
        let host = address[..<c]
        let port = address[address.index(after: c)...]
        guard !host.isEmpty, !host.contains(where: \.isWhitespace), let p = Int(port), (1...65535).contains(p) else { return false }
        return true
    }

    public static func validate(address: String, code: String) -> WifiPairInput {
        let a = address.trimmingCharacters(in: .whitespaces)
        let c = code.trimmingCharacters(in: .whitespaces)
        if a.isEmpty { return .empty }
        guard validAddress(a) else { return .invalidAddress }
        if c.isEmpty { return .connect(address: a) }
        return validCode(c) ? .pair(address: a, code: c) : .invalidCode
    }

    public var isSubmittable: Bool {
        switch self {
        case .connect, .pair: true
        default: false
        }
    }
}

public struct Selection: Sendable, Equatable {
    public private(set) var keys: Set<String> = []

    public init() {}

    public mutating func toggle(_ k: String) {
        if keys.contains(k) { keys.remove(k) } else { keys.insert(k) }
    }

    public mutating func selectAll(_ all: [String]) { keys = Set(all) }
    public mutating func clear() { keys.removeAll() }
    public mutating func retain(_ live: [String]) { keys.formIntersection(live) }
    public func contains(_ k: String) -> Bool { keys.contains(k) }
    public func allSelected(total: Int) -> Bool { total > 0 && keys.count == total }
}
