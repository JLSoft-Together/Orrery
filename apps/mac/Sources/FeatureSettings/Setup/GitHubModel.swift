import Foundation
import Observation
import OrreryBridge

public struct GitHubRow: Sendable, Equatable, Identifiable {
    public var id: String
    public var login: String
    public var name: String?
    public var scopes: [String]
    public var isDefault: Bool

    public static func list(_ v: JSONValue?) -> [GitHubRow] {
        (v?["accounts"]?.array ?? []).compactMap { r in
            guard let id = r["id"]?.string, !id.isEmpty, let login = r["login"]?.string, !login.isEmpty else { return nil }
            let name = r["name"]?.string.flatMap { $0.isEmpty ? nil : $0 }
            return GitHubRow(id: id, login: login, name: name, scopes: (r["scopes"]?.array ?? []).compactMap(\.string), isDefault: r["isDefault"]?.bool ?? false)
        }
    }

    public var detail: String? {
        let text = ([name].compactMap { $0 } + scopes).joined(separator: ", ")
        return text.isEmpty ? nil : text
    }
}

@MainActor
@Observable
public final class GitHubModel {
    static let list = "ccm:gh-accounts"
    public static let tokenURL = "https://github.com/settings/tokens/new?scopes=repo,read:org,workflow&description=Orrery"

    public let desk: SetupDesk
    public var token = ""
    @ObservationIgnored private let store: SettingsChannelStore

    init(store: SettingsChannelStore) {
        self.store = store
        desk = SetupDesk { $0 == "cancelled" ? nil : SetupNote(Self.errorKey($0)) }
        desk.late = { [store] _ in Task { await store.fetch(Self.list) } }
    }

    nonisolated static func errorKey(_ code: String) -> String {
        switch code {
        case "invalid": "m4.gh.err.invalid"
        case "no-keychain": "m4.gh.err.keychain"
        case "network": "m4.gh.err.network"
        case "not-found": "m4.gh.err.notFound"
        default: "m4.gh.err.failed"
        }
    }

    public var rows: [GitHubRow] { GitHubRow.list(store.value(Self.list)) }

    public func add() async {
        guard desk.idle else { return }
        guard let secret = SetupText.take(&token) else {
            desk.say(SetupNote("m4.err.empty"))
            return
        }
        await change("ccm:gh-account-add", .string(secret), secret: secret, done: "m4.gh.added")
    }

    public func remove(_ id: String) async {
        await change("ccm:gh-account-remove", .string(id), done: "m4.gh.removed")
    }

    public func makeDefault(_ id: String) async {
        await change("ccm:gh-account-default", .string(id))
    }

    private func change(_ channel: String, _ arg: JSONValue, secret: String? = nil, done: String? = nil) async {
        guard let v = await desk.run(channel, [arg], secret: secret) else { return }
        store.put(Self.list, v)
        if let done { desk.say(SetupNote(done, ok: true)) }
    }

    func leave() {
        token = ""
        desk.reset()
    }
}
