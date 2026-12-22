import Foundation
import OrreryBridge

public struct BuiltApk: Sendable, Equatable, Identifiable {
    public static let shown = 5

    public var id: String
    public var name: String
    public var file: String

    public static func list(_ v: JSONValue?) -> [BuiltApk] {
        let rows = (v?.array ?? []).compactMap { s -> (Double, BuiltApk)? in
            guard let id = s["id"]?.string, let path = s["apk"]?["path"]?.string, path.lowercased().hasSuffix(".apk") else { return nil }
            let app = [s["apk"]?["applicationId"]?.string, s["configName"]?.string].compactMap { $0 }.first { !$0.isEmpty } ?? "APK"
            let variant = s["apk"]?["variant"]?.string ?? ""
            let file = path.split(separator: "/").last.map(String.init) ?? path
            return (s["startedAt"]?.number ?? 0, BuiltApk(id: id, name: variant.isEmpty ? app : "\(app) \(variant)", file: file))
        }
        return rows.sorted { $0.0 > $1.0 }.prefix(shown).map(\.1)
    }
}

extension RemoteModel {
    static let runSessions = "ccm:run-sessions"

    public var builtApks: [BuiltApk] { BuiltApk.list(store.value(Self.runSessions)) }

    public func reloadApks() async {
        await store.fetch(Self.runSessions)
    }

    nonisolated static func apkFailure(_ code: String) -> SetupNote? {
        let known = ["off", "invalid", "none", "offline", "notFound", "limit", "noApk", "gone", "outside", "notApk", "lan"]
        return known.contains(code) ? SetupNote("m4b.apk.err.\(code)") : failure(code)
    }

    func sendApk(_ id: String) async {
        guard desk.idle else { return }
        guard let reply = await desk.run("ccm:remote-offer-apk", [.string(id)], explain: { Self.apkFailure($0) }) else { return }
        let sent = reply["sent"]?.int ?? 0
        guard reply["ok"]?.bool == true, sent > 0 else {
            desk.say(SetupNote("m4b.apk.err.none"))
            return
        }
        desk.say(SetupNote("m4b.apk.sent", ok: true, arg: String(sent)))
    }
}

extension RemoteAsk {
    var destructive: Bool {
        switch self {
        case .enable, .relayToken, .relayQuick, .share: false
        default: true
        }
    }
}
