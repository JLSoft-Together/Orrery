import Foundation
import Observation
import OrreryBridge

@MainActor
@Observable
public final class DeviceToolSession {
    public enum Kind {
        case capture(DeviceCaptureModel)
        case uiTest(DeviceUiTestModel)
        case appData(DeviceAppDataModel)
        case perf(DevicePerfModel)
        case files(DeviceFilesModel)
    }

    public let tool: DeviceTool
    public let deviceName: String
    public let kind: Kind

    public init(tool: DeviceTool, deviceId: String, deviceName: String, hub: ChannelHub, defaults: UserDefaults = .standard, paste: DeviceAgentPaste? = nil) {
        self.tool = tool
        self.deviceName = deviceName
        switch tool {
        case .capture: kind = .capture(DeviceCaptureModel(id: deviceId, hub: hub, paste: paste))
        case .uiTest: kind = .uiTest(DeviceUiTestModel(id: deviceId, hub: hub, defaults: defaults))
        case .appData: kind = .appData(DeviceAppDataModel(id: deviceId, hub: hub, defaults: defaults))
        case .perf: kind = .perf(DevicePerfModel(id: deviceId, label: deviceName, hub: hub, defaults: defaults))
        case .files: kind = .files(DeviceFilesModel(id: deviceId, hub: hub, defaults: defaults))
        }
    }

    public func end() async {
        switch kind {
        case .appData(let m): await m.end()
        case .capture(let m): await m.end()
        case .files(let m): m.end()
        default: break
        }
    }
}

public extension DevicesModel {
    func makeToolSession(_ tool: DeviceTool, _ row: DeviceRow) -> DeviceToolSession? {
        guard let id = row.adb?.id else { return nil }
        return DeviceToolSession(tool: tool, deviceId: id, deviceName: row.name, hub: hub, paste: paste)
    }
}
