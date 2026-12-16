import Foundation
import OrreryBridge

public struct UpdateSnapshot: Sendable, Equatable {
    public static let errorCodes: Set<String> = [
        "offline", "feed", "no-asset", "no-digest", "digest", "download", "disk", "install", "mac-readonly", "incomplete", "denied",
        "signature", "asset-name", "no-key", "min-os", "channel", "not-newer",
    ]
    public static let pageOnlyCodes: Set<String> = ["no-asset", "no-digest", "no-key", "min-os", "channel", "asset-name"]

    public var current: String
    public var kind: String
    public var canDownload: Bool
    public var phase: String
    public var version: String?
    public var notes: String
    public var assetName: String?
    public var assetSize: Int
    public var received: Int
    public var total: Int
    public var bps: Int
    public var error: String?
    public var autoCheck: Bool
    public var skipped: String?
    public var checkedAt: Double?

    public init(_ v: JSONValue?) {
        current = v?["current"]?.string ?? "-"
        kind = v?["kind"]?.string ?? "mac"
        canDownload = v?["canDownload"]?.bool ?? true
        phase = v?["phase"]?.string ?? "idle"
        let r = v?["release"]
        version = r?["version"]?.string
        notes = r?["notes"]?.string ?? ""
        assetName = r?["asset"]?["name"]?.string
        assetSize = r?["asset"]?["size"]?.int ?? 0
        received = v?["progress"]?["received"]?.int ?? 0
        total = v?["progress"]?["total"]?.int ?? 0
        bps = v?["progress"]?["bps"]?.int ?? 0
        error = v?["error"]?.string
        autoCheck = v?["autoCheck"]?.bool ?? true
        skipped = v?["skipped"]?.string
        checkedAt = v?["checkedAt"]?.number
    }

    public var hasRelease: Bool { version != nil && ["available", "downloading", "ready", "installing"].contains(phase) }
    public var downloading: Bool { phase == "downloading" }
    public var busy: Bool { ["checking", "downloading", "installing"].contains(phase) }
    public var fraction: Double? { total > 0 ? min(1, Double(received) / Double(total)) : nil }
    public var percent: Int? { fraction.map { Int(($0 * 100).rounded(.down)) } }
    public var pageOnly: Bool {
        !canDownload || assetName == nil || error.map { Self.pageOnlyCodes.contains($0) } == true
    }
    public var showFile: Bool { error == "install" || error == "incomplete" }
    public var errorKey: String? {
        guard let e = error else { return nil }
        return Self.errorCodes.contains(e) ? "upd.error.\(e)" : "upd.error.unknown"
    }
    public var megabytesReceived: String { Self.megabytes(received) }
    public var megabytesTotal: String { Self.megabytes(total > 0 ? total : assetSize) }
    public var megabytesPerSecond: String { Self.megabytes(bps) }

    public static func megabytes(_ bytes: Int) -> String {
        let mb = Double(bytes) / 1_048_576
        return String(format: bytes >= 104_857_600 ? "%.0f" : "%.1f", mb)
    }
}
