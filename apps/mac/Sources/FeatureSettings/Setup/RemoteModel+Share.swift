import Foundation
import OrreryBridge
import OrreryUI

public enum ShareLimits {
    public static let presets = [1800, 3600, 14_400, 86_400]
    public static let ttl = 1800...86_400
    public static let panesMax = 16

    public static func unit(_ seconds: Int) -> (key: String, n: Int) {
        seconds < 3600 ? ("m4b.share.ttl.min", max(1, seconds / 60)) : ("m4b.share.ttl.hour", seconds / 3600)
    }

    public static func text(_ seconds: Int) -> String {
        let u = unit(seconds)
        return L.f(u.key, String(u.n))
    }
}

public struct SharePane: Sendable, Equatable, Identifiable {
    public var key: String
    public var agent: String
    public var title: String
    public var id: String { key }
    public var label: String { title.isEmpty || title == agent ? agent : "\(agent), \(title)" }

    public init(key: String, agent: String, title: String) {
        self.key = key
        self.agent = agent
        self.title = title
    }
}

public struct GuestLink: Sendable, Equatable, Identifiable {
    public var id: String
    public var panes: [String]
    public var exp: Double
    public var used: Bool
    public var live: Bool

    public static func list(_ v: JSONValue?) -> [GuestLink] {
        (v?["links"]?.array ?? []).compactMap { l in
            guard let id = l["id"]?.string else { return nil }
            return GuestLink(id: id, panes: (l["panes"]?.array ?? []).compactMap(\.string), exp: l["exp"]?.number ?? 0, used: l["used"]?.bool ?? false, live: l["live"]?.bool ?? false)
        }
    }

    public func stateKey(_ now: Double) -> String {
        if live { return "m4b.share.state.open" }
        if now >= exp { return "m4b.share.state.expired" }
        return used ? "m4b.share.state.used" : "m4b.share.state.waiting"
    }

    static func scrub(_ v: JSONValue) -> JSONValue {
        guard case .object(var o) = v else { return v }
        o["url"] = nil
        return .object(o)
    }
}

public struct GuestCreated: Sendable, Equatable {
    public var id: String
    public var url: String
    public var exp: Double

    init?(_ v: JSONValue) {
        guard let id = v["id"]?.string, let url = v["url"]?.string, !url.isEmpty else { return nil }
        self.id = id
        self.url = url
        exp = v["exp"]?.number ?? 0
    }
}

extension RemoteModel {
    static let guest = "ccm:remote-guest"

    public var guestLinks: [GuestLink] { GuestLink.list(store.value(Self.guest)) }

    public var canShare: Bool {
        relayState.ready && statusJSON?["relayRegistered"]?.bool != false && statusJSON?["running"]?.bool == true
    }

    var pickedPanes: [SharePane] {
        sharePanes().filter { shareKeys.contains($0.key) }
    }

    public func toggleShare(_ key: String) {
        if let i = shareKeys.firstIndex(of: key) {
            shareKeys.remove(at: i)
        } else if shareKeys.count < ShareLimits.panesMax {
            shareKeys.append(key)
        }
    }

    public func askShare() {
        let picked = pickedPanes
        guard !picked.isEmpty, picked.count <= ShareLimits.panesMax else {
            desk.say(SetupNote("m4b.share.err.pick"))
            return
        }
        guard ShareLimits.ttl.contains(shareTTL) else {
            desk.say(SetupNote("m4b.share.err.ttl"))
            return
        }
        ask(.share(keys: picked.map(\.key), names: picked.map(\.label), ttl: shareTTL))
    }

    nonisolated static func shareFailure(_ code: String) -> SetupNote? {
        let known = ["no_relay", "invalid", "kind", "full", "notFound", "off"]
        return known.contains(code) ? SetupNote("m4b.share.err.\(code)") : failure(code)
    }

    func createLink(_ keys: [String], _ ttl: Int) async {
        guard desk.idle else { return }
        let mine = desk.epoch
        let args: JSONValue = .object(["op": .string("create"), "panes": .array(keys.map { .string($0) }), "ttl": .number(Double(ttl))])
        let reply = await desk.run(Self.guest, [args], explain: { Self.shareFailure($0) })
        guard mine == desk.epoch else { return }
        guard let reply, let made = GuestCreated(reply) else {
            if reply != nil { desk.say(SetupNote("m4b.share.err.noLink")) }
            return await reloadGuest()
        }
        store.put(Self.guest, reply)
        created = made
        shareKeys = []
    }

    func revokeLink(_ id: String) async {
        guard desk.idle else { return }
        let mine = desk.epoch
        let args: JSONValue = .object(["op": .string("revoke"), "id": .string(id)])
        let ok = await desk.run(Self.guest, [args], explain: { Self.shareFailure($0) }) != nil
        guard mine == desk.epoch else { return }
        if ok, created?.id == id { created = nil }
        await reloadGuest()
    }

    public func reloadGuest() async {
        await store.fetch(Self.guest)
        syncCreated()
    }

    func syncCreated() {
        guard let made = created, let v = store.value(Self.guest), v["ok"]?.bool != false else { return }
        let time = now().timeIntervalSince1970
        if !GuestLink.list(v).contains(where: { $0.id == made.id && !$0.used && $0.exp > time }) { created = nil }
    }

    public func closeCreated() { created = nil }

    public func copyCreated() {
        if let made = created { copy(made.url) }
    }
}
