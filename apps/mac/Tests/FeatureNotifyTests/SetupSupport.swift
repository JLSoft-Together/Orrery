import Foundation
import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureSettings

final class HeldChannels: Channels, @unchecked Sendable {
    typealias Reply = Result<JSONValue, ChannelError>
    private let lock = NSLock()
    private var held: Set<String> = []
    private var waiting: [String: [CheckedContinuation<Reply, Never>]] = [:]
    let fake: FakeChannels

    init(_ replies: [String: JSONValue] = [:]) {
        fake = FakeChannels(SettingsFixtures.replies.merging(replies) { _, b in b })
    }

    func hold(_ channel: String) { lock.withLock { _ = held.insert(channel) } }

    func pending(_ channel: String) -> Int { lock.withLock { waiting[channel]?.count ?? 0 } }

    func release(_ channel: String, _ reply: Reply) {
        let next = lock.withLock { () -> CheckedContinuation<Reply, Never>? in
            held.remove(channel)
            guard var list = waiting[channel], !list.isEmpty else { return nil }
            let first = list.removeFirst()
            waiting[channel] = list
            return first
        }
        next?.resume(returning: reply)
    }

    func call(_ channel: String, _ args: [JSONValue]) async -> Reply {
        let reply = await fake.call(channel, args)
        guard lock.withLock({ held.contains(channel) }) else { return reply }
        return await withCheckedContinuation { c in lock.withLock { waiting[channel, default: []].append(c) } }
    }

    func args(_ channel: String) -> [[JSONValue]] { fake.calls.filter { $0.0 == channel }.map(\.1) }
}

@MainActor
struct SetupRig {
    let model: SettingsModel
    let hub: ChannelHub
    let ch: HeldChannels

    init(_ replies: [String: JSONValue] = [:], page: SettingsPage) async {
        ch = HeldChannels(replies)
        hub = ChannelHub(channels: ch)
        let d = UserDefaults(suiteName: "setup-\(UUID().uuidString)")!
        model = SettingsModel(theme: ThemeStore(defaults: d), defaults: d)
        model.doors.open = { _ in XCTFail("no browser in tests") }
        model.doors.pickFolder = { _, done in done(nil) }
        model.hub = hub
        model.page = page
        await model.refreshPage()
    }

    func emit(_ name: String, _ payload: JSONValue) { hub.emit(ChannelEvent(name: name, payload: payload)) }

    func until(_ what: String = "condition", _ ok: @MainActor () -> Bool) async {
        for _ in 0..<400 {
            if ok() { return }
            try? await Task.sleep(for: .milliseconds(5))
        }
        XCTFail("timeout: \(what)")
    }

    func dump() -> String {
        let live = hub.channels
        hub.channels = OfflineChannels()
        defer { hub.channels = live }
        var out = ""
        Swift.dump(hub, to: &out)
        Swift.dump(model.channels.data, to: &out)
        Swift.dump(model.telegram, to: &out)
        Swift.dump(model.github, to: &out)
        Swift.dump(model.remote, to: &out)
        return out
    }
}

let okReply: JSONValue = .object(["ok": .bool(true)])

func failReply(_ code: String, _ detail: String? = nil) -> JSONValue {
    var o: [String: JSONValue] = ["ok": .bool(false), "error": .string(code)]
    if let detail { o["detail"] = .string(detail) }
    return .object(o)
}
