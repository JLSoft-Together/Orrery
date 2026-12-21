import AppKit
import Foundation
import Observation
import OrreryBridge

public struct CaptureShot {
    public let image: NSImage
    public let width: Int
    public let height: Int
}

@MainActor
@Observable
public final class DeviceCaptureModel {
    let id: String
    @ObservationIgnored let hub: ChannelHub
    @ObservationIgnored private var gen = 0
    var state: ToolLoad<CaptureShot> = .idle
    public private(set) var copied = false

    public init(id: String, hub: ChannelHub) {
        self.id = id
        self.hub = hub
    }

    public func load() async {
        gen += 1
        let g = gen
        state = .loading
        copied = false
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

    static func shot(_ v: JSONValue) -> CaptureShot? {
        guard let url = v["png"]?.string, let comma = url.firstIndex(of: ",") else { return nil }
        guard let data = Data(base64Encoded: String(url[url.index(after: comma)...])), let image = NSImage(data: data) else { return nil }
        return CaptureShot(image: image, width: ToolInt.count(v.num("width")), height: ToolInt.count(v.num("height")))
    }
}
