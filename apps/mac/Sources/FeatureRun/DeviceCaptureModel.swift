import AppKit
import Foundation
import Observation
import OrreryBridge
import OrreryUI

public struct CaptureShot {
    public let image: NSImage
    public let data: Data
    public let width: Int
    public let height: Int
}

public enum CaptureMode: String, CaseIterable, Hashable {
    case shot, record, tree
}

public struct ShotInsert: Equatable {
    public var text: String
    public var error: Bool
}

@MainActor
@Observable
public final class DeviceCaptureModel {
    let id: String
    @ObservationIgnored let hub: ChannelHub
    @ObservationIgnored let paste: DeviceAgentPaste?
    @ObservationIgnored let shotBase: URL
    @ObservationIgnored private var gen = 0
    var state: ToolLoad<CaptureShot> = .idle
    public private(set) var copied = false
    public private(set) var insert: ShotInsert?
    public var mode: CaptureMode = .shot
    public let record: DeviceRecordModel
    public let tree: DeviceUiTreeModel

    public init(id: String, hub: ChannelHub, paste: DeviceAgentPaste? = nil, shotBase: URL = FileManager.default.temporaryDirectory) {
        self.id = id
        self.hub = hub
        self.paste = paste
        self.shotBase = shotBase
        record = DeviceRecordModel(id: id, hub: hub)
        tree = DeviceUiTreeModel(id: id, hub: hub)
    }

    public var targets: [AgentTarget] { paste?.targets() ?? [] }

    public func load() async {
        gen += 1
        let g = gen
        state = .loading
        copied = false
        insert = nil
        let r = DeviceToolCall.outcome(await hub.call("ccm:dev-screencap", [.string(id)]))
        guard g == gen else { return }
        switch r {
        case .failure(let f):
            state = .failed(f.text)
        case .success(let v):
            if let shot = Self.shot(v) {
                state = .ready(shot)
            } else {
                state = .failed(DeviceToolText.message(code: "capture-failed", detail: nil))
            }
        }
    }

    public func copy() {
        guard let shot = state.value else { return }
        NSPasteboard.general.clearContents()
        copied = NSPasteboard.general.writeObjects([shot.image])
    }

    public func insertPath(into target: AgentTarget, device: String) async {
        guard let shot = state.value, let paste else { return }
        guard let url = ShotStore.write(shot.data, device: device, base: shotBase) else {
            insert = ShotInsert(text: L.s("devtools.capture.insertFailed"), error: true)
            return
        }
        let result = await paste.input.insert(ShotStore.insertText(url.path), into: target.target)
        switch result {
        case .pasted: insert = ShotInsert(text: L.f("devtools.capture.inserted", target.title), error: false)
        case .logged, .unavailable: insert = ShotInsert(text: L.s("devtools.capture.insertUnavailable"), error: true)
        }
    }

    public func end() async {
        await record.end()
    }

    static func shot(_ v: JSONValue) -> CaptureShot? {
        guard let url = v["png"]?.string, let data = DeviceRecordModel.imageData(url), let image = NSImage(data: data) else { return nil }
        return CaptureShot(image: image, data: data, width: ToolInt.count(v.num("width")), height: ToolInt.count(v.num("height")))
    }
}
