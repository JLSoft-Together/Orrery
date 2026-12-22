import Foundation
import OrreryBridge
import OrreryUI

public struct RelayAccount: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String

    static func list(_ v: JSONValue) -> [RelayAccount] {
        (v["accounts"]?.array ?? []).compactMap { a in
            guard let id = a["id"]?.string, !id.isEmpty else { return nil }
            let name = a["name"]?.string ?? ""
            return RelayAccount(id: id, name: name.isEmpty ? id : name)
        }
    }
}

public struct RelayState: Sendable, Equatable {
    public var state: String
    public var url: String?
    public var account: String?
    public var error: String?
    public var warning: String?
    public var update: Bool

    public init(_ v: JSONValue?) {
        let text: (String) -> String? = { key in v?[key]?.string.flatMap { $0.isEmpty ? nil : $0 } }
        state = text("state") ?? "none"
        url = text("url")
        account = text("account")
        error = text("error").map { String(SetupText.clean($0).prefix(40)) }
        warning = text("warning").map { String(SetupText.clean($0).prefix(40)) }
        update = v?["updateAvailable"]?.bool ?? false
    }

    public var ready: Bool { state == "ready" }

    public var key: String {
        ["ready", "deploying", "error", "none"].contains(state) ? "m4b.relay.state.\(state)" : "m4b.relay.state.unknown"
    }

    public var status: SessionStatus {
        switch state {
        case "ready": .done
        case "deploying": .working
        case "error": .error
        case "none": .idle
        default: .unknown
        }
    }
}

extension RemoteModel {
    static let relay = "ccm:remote-relay-status"
    static let relayDeploy = "ccm:remote-relay-deploy"
    static let relayQuickChannel = "ccm:remote-relay-quick"

    public var relayState: RelayState { RelayState(store.value(Self.relay)) }

    public var relayWorking: Bool {
        relayState.state == "deploying" || desk.busy.contains(Self.relayDeploy) || desk.busy.contains(Self.relayQuickChannel)
    }

    private func reloadRelay() async {
        await store.fetch(Self.relay)
        await store.fetch(Self.status)
    }

    public func askRelayToken() {
        guard !relayToken.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            desk.say(SetupNote("m4b.relay.tokenEmpty"))
            return
        }
        ask(.relayToken)
    }

    func sendRelayToken() async {
        guard desk.idle, let secret = SetupText.take(&relayToken) else { return }
        let mine = desk.epoch
        let reply = await desk.run("ccm:remote-relay-token", [.string(secret)], secret: secret)
        guard mine == desk.epoch else { return }
        guard let reply else { return await reloadRelay() }
        relayQuickPick = false
        relayAccounts = RelayAccount.list(reply)
        if relayAccounts.count == 1 {
            await deployRelay(relayAccounts[0].id)
        } else {
            await reloadRelay()
        }
    }

    func clipboardRelay() async {
        guard desk.idle else { return }
        let mine = desk.epoch
        let reply = await desk.run("ccm:remote-relay-clipboard", [], keep: ["pick_account"]) { code in
            code == "none" ? SetupNote("m4b.relay.clipNone") : Self.failure(code)
        }
        guard mine == desk.epoch else { return }
        guard let reply else { return await reloadRelay() }
        relayQuickPick = false
        relayAccounts = RelayAccount.list(reply)
        if relayAccounts.count == 1 {
            await deployRelay(relayAccounts[0].id)
        } else {
            await reloadRelay()
        }
    }

    func quickRelay() async {
        guard desk.idle else { return }
        let mine = desk.epoch
        let reply = await desk.run(Self.relayQuickChannel, [.null], keep: ["pick_account"])
        guard mine == desk.epoch else { return }
        relayQuickPick = true
        relayAccounts = reply.map(RelayAccount.list) ?? []
        await reloadRelay()
    }

    public func deployRelay(_ account: String) async {
        guard desk.idle else { return }
        let channel = relayQuickPick ? Self.relayQuickChannel : Self.relayDeploy
        relayAccounts = []
        await act(channel, [.string(account)])
        await store.fetch(Self.relay)
    }

    public func updateRelay() async {
        guard desk.idle else { return }
        await act(Self.relayDeploy, [.string("")])
        await store.fetch(Self.relay)
    }

    public func cancelRelay() async {
        _ = await desk.hub?.call("ccm:remote-relay-cancel", [])
    }

    func removeRelay(deleteWorker: Bool) async {
        guard desk.idle else { return }
        relayAccounts = []
        await act("ccm:remote-relay-remove", [.object(["deleteWorker": .bool(deleteWorker)])])
        await store.fetch(Self.relay)
        await reloadGuest()
    }

    public func deleteWorker() async {
        await removeRelay(deleteWorker: true)
    }
}
