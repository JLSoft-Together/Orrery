import Foundation
import OrreryBridge
import OrreryUI

public enum QrStatus: String, Sendable, Equatable {
    case waiting, pairing, connecting, connected, failed, timeout, cancelled

    public var isLive: Bool { self == .waiting || self == .pairing || self == .connecting }
}

public struct QrSession: Sendable, Equatable {
    public var id: String
    public var payload: String
    public var status: QrStatus
    public var detail: String?

    public init(id: String, payload: String, status: QrStatus = .waiting, detail: String? = nil) {
        self.id = id
        self.payload = payload
        self.status = status
        self.detail = detail
    }
}

public enum DevErrorText {
    static let codes: Set<String> = [
        "denied", "invalid", "adb-missing", "connect-failed", "pair-failed", "not-connected", "no-ip", "tcpip-failed",
        "timeout", "mdns-unavailable", "no-devices", "capture-failed", "secure", "dump-failed", "launch-failed",
        "no-manifest", "unsupported",
    ]

    public static func isIgnored(_ code: String?) -> Bool { code == "cancelled" }

    public static func message(code: String?, detail: String?) -> String {
        guard let code, !code.isEmpty else { return detail ?? L.s("devices.error.denied") }
        guard codes.contains(code) else { return code }
        return L.s("devices.error.\(code)")
    }
}

public enum RowAction: String, Sendable, CaseIterable {
    case toWifi, disconnect, reconnect, forget

    public static func actions(for d: AdbDevice) -> [RowAction] {
        if !d.online { return d.transport == "wifi" ? [.reconnect, .forget] : [.forget] }
        if d.transport == "wifi" { return [.disconnect] }
        return d.transport == "usb" && d.state == "ready" ? [.toWifi] : []
    }
}

public enum DeviceTool: String, Sendable, CaseIterable, Identifiable {
    case capture, uiTest, appData, perf, files

    public var id: String { rawValue }
}

public extension DevicesDTO {
    static func qrStart(_ v: JSONValue) -> Result<QrSession, DevResult> {
        if let id = v["id"]?.string, let payload = v["payload"]?.string, !id.isEmpty { return .success(QrSession(id: id, payload: payload)) }
        return .failure(result(v))
    }

    static func qrEvent(_ v: JSONValue) -> (id: String, status: QrStatus, detail: String?)? {
        guard v["type"]?.string == "qr", let id = v["id"]?.string, let s = v["status"]?.string, let status = QrStatus(rawValue: s) else { return nil }
        return (id, status, v.opt("detail"))
    }

    static func firstFailure(_ v: JSONValue) -> DevResult? {
        if let list = v.array {
            return list.compactMap { $0["result"].map(result) }.first { !$0.ok && !DevErrorText.isIgnored($0.error) }
        }
        let r = result(v)
        return r.ok || DevErrorText.isIgnored(r.error) ? nil : r
    }

    static func idsArgs(_ ids: [String]) -> [JSONValue] { [.array(ids.map { .string($0) })] }
    static func idArgs(_ id: String) -> [JSONValue] { [.string(id)] }
    static func autoConnectArgs(_ on: Bool) -> [JSONValue] { [.bool(on)] }
}
