import Foundation
import OrreryBridge

public enum DevicesFilter: String, Sendable, CaseIterable, Identifiable {
    case all, remote, adb, emulator

    public var id: String { rawValue }

    public func matches(_ row: DeviceRow) -> Bool {
        switch self {
        case .all: true
        case .remote: row.remote != nil
        case .adb: row.adb != nil && row.kind == .phone
        case .emulator: row.kind == .emulator
        }
    }

    public static func counts(_ rows: [DeviceRow]) -> [DevicesFilter: Int] {
        Dictionary(uniqueKeysWithValues: allCases.map { f in (f, rows.filter(f.matches).count) })
    }

    public static func visible(_ counts: [DevicesFilter: Int]) -> [DevicesFilter] {
        allCases.filter { $0 != .remote || (counts[$0] ?? 0) > 0 }
    }
}

public struct DeviceCapabilities: Sendable, Equatable {
    public var hasDevices: Bool
    public var hasApkSize: Bool
    public var hasDeviceCapture: Bool
    public var tools: Set<DeviceTool>

    public func has(_ tool: DeviceTool) -> Bool { hasDevices && tools.contains(tool) }
}

extension DevicesModel {
    public var caps: DeviceCapabilities {
        DeviceCapabilities(hasDevices: available, hasApkSize: available && apkSizeReady, hasDeviceCapture: available && enabledTools.contains(.capture), tools: enabledTools)
    }

    public var shownRows: [DeviceRow] { rows.filter(filter.matches) }
    public var filterCounts: [DevicesFilter: Int] { DevicesFilter.counts(rows) }
}
