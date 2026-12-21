import Foundation
import OrreryBridge
import OrreryUI

extension NewSessionModel {
    public var accountChoices: [LaunchAccountChoice] { accounts.choices[agent.rawValue] ?? [] }

    public var showAccounts: Bool { (machine?.info.isLocal ?? false) && accountChoices.count > 1 }

    public var accountNow: String? {
        let list = accountChoices
        return [account, accounts.picks[agent.rawValue]].compactMap { $0 }.first { id in list.contains { $0.id == id } }
    }

    public func setAccount(_ id: String) {
        if accountChoices.contains(where: { $0.id == id }) { account = id }
    }

    public func loadAccounts() async {
        guard let fresh = await hooks.accounts() else { return }
        accounts = fresh
        if let a = account, !accountChoices.contains(where: { $0.id == a }) { account = nil }
    }

    func ensureAccount() async -> AccountSwitch? {
        let key = agent.rawValue
        guard showAccounts, let want = account, want != accounts.picks[key] else { return AccountSwitch(key: key, previous: nil) }
        let previous = accounts.picks[key]
        guard await hooks.pickAccount(key, want) else {
            error = L.s("launch.accountFailed")
            return nil
        }
        accounts.picks[key] = want
        return AccountSwitch(key: key, previous: previous)
    }

    func revertAccount(_ change: AccountSwitch) async {
        guard let previous = change.previous else { return }
        if await hooks.pickAccount(change.key, previous) { accounts.picks[change.key] = previous }
    }
}

struct AccountSwitch {
    let key: String
    let previous: String?
}
