import Foundation
@preconcurrency import OrreryFFI

public enum PhoneTone: String, Sendable, Decodable {
    case idle, live, alert
}

public struct PhoneChipState: Sendable, Equatable, Decodable {
    public var show: Bool
    public var tone: PhoneTone
    public var connected: Double
    public var paired: Double
    public var pushOn: Double
    public var pushReady: Double
    public var blocked: Double
    public var pushMuted: Bool

    public var count: Int { Int(connected > 0 ? connected : paired) }
}

public struct CliVersionRow: Sendable, Equatable, Decodable, Identifiable {
    public var id: String
    public var installed: String
    public var verified: String
    public var outdated: Bool
    public var newer: Bool
}

public enum ChipCore {
    public static func phone(status: JSONValue, blocks: JSONValue, now: Date = Date()) -> PhoneChipState? {
        guard let out = try? phoneChipJson(statusJson: status.jsonText, blocksJson: blocks.jsonText, nowMs: now.timeIntervalSince1970 * 1000) else { return nil }
        return JSONValue.parse(out)?.decode(PhoneChipState.self)
    }

    public static func cliRows(_ versions: JSONValue) -> [CliVersionRow] {
        guard let out = try? cliRowsJson(versionsJson: versions.jsonText) else { return [] }
        return JSONValue.parse(out)?.decode([CliVersionRow].self) ?? []
    }

    public static func updateCommand(_ id: String) -> String { cliUpdateCommand(id: id) }

    public static func doctorCommand(_ id: String) -> String { cliDoctorCommand(id: id) }
}
