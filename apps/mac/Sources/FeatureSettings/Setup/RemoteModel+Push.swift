import Foundation
import OrreryBridge

public struct PushState: Sendable, Equatable {
    public var configured: Bool
    public var project: String?
    public var error: String?

    public init(_ v: JSONValue?) {
        configured = v?["configured"]?.bool ?? false
        project = v?["projectId"]?.string.flatMap { $0.isEmpty ? nil : $0 }
        error = v?["error"]?.string.flatMap { $0.isEmpty ? nil : String(SetupText.clean($0).prefix(40)) }
    }
}

extension RemoteModel {
    public func setupPush(_ files: PushFiles) async {
        guard desk.idle else { return }
        let mine = desk.epoch
        let done = await act(PushFiles.channel, files.args)
        guard mine == desk.epoch else { return }
        await store.fetch(Self.push)
        if done { desk.say(SetupNote("m4b.push.setupDone", ok: true)) }
    }

    func removePush() async {
        guard desk.idle else { return }
        let mine = desk.epoch
        await act("ccm:remote-push-remove", [])
        guard mine == desk.epoch else { return }
        await store.fetch(Self.push)
    }

    static let push = "ccm:remote-push-status"

    public var pushState: PushState { PushState(store.value(Self.push)) }

    func sendPush(_ id: String, _ patch: [String: JSONValue]) async {
        await act("ccm:remote-push-device", [.object(patch.merging(["deviceId": .string(id)]) { a, _ in a })])
    }

    public func setPush(_ phone: PairedDevice, _ on: Bool) async {
        guard desk.idle else { return }
        await sendPush(phone.id, ["on": .bool(on)])
    }

    public func setContent(_ phone: PairedDevice, _ on: Bool) async {
        guard desk.idle else { return }
        if on {
            ask(.includeContent(id: phone.id, name: phone.confirmName))
        } else {
            await sendPush(phone.id, ["content": .bool(false)])
        }
    }

    public func testPush(_ phone: PairedDevice) async {
        let args: [JSONValue] = [.object(["deviceId": .string(phone.id)])]
        guard await desk.run("ccm:remote-push-test", args) != nil else { return }
        desk.say(SetupNote("m4b.push.sent", ok: true))
    }
}
