import Foundation
import OrreryBridge

struct AccountUse {
    struct Pane: Equatable {
        var tab: String
        var provider: String
    }

    private var used: [String: (provider: String, account: String)] = [:]

    mutating func note(live: [Pane], picks: [String: String]) {
        let ids = Set(live.map(\.tab))
        used = used.filter { ids.contains($0.key) }
        for pane in live where used[pane.tab] == nil {
            guard let account = picks[pane.provider] else { continue }
            used[pane.tab] = (pane.provider, account)
        }
    }

    func ids(_ provider: String, live: [Pane]) -> [String] {
        let tabs = Set(live.filter { $0.provider == provider }.map(\.tab))
        return Set(used.filter { tabs.contains($0.key) && $0.value.provider == provider }.map(\.value.account)).sorted()
    }

    static func blocked(_ ids: [String], all: [String]) -> [String] {
        ids.contains(AccountChips.autoId) ? Set(ids + all).sorted() : ids
    }

    static func picks(_ menus: [AccountChipMenu]) -> [String: String] {
        var out: [String: String] = [:]
        for m in menus {
            out[m.provider] = m.autoRow == true ? AccountChips.autoId : m.rows.first(where: \.checked)?.id
        }
        return out
    }
}

extension AppModel {
    private var liveAgentPanes: [AccountUse.Pane] {
        workspace.layout.allTabs.compactMap { tab in
            guard tab.source == .shell, let cmd = tab.command, AgentCommand.isAgent(cmd), terminals.isLiveHub(tab.id) else { return nil }
            return AccountUse.Pane(tab: tab.id, provider: cmd.split(separator: " ").first.map(String.init) ?? "")
        }
    }

    func noteAccountUse() {
        shell.accountUse.note(live: liveAgentPanes, picks: AccountUse.picks(shell.accounts))
    }

    func wireAccounts() {
        settings.accounts.willPick = { [weak self] in self?.noteAccountUse() }
        settings.accounts.inUse = { [weak self] provider in
            guard let self else { return [] }
            self.noteAccountUse()
            let all = self.shell.accounts.first { $0.provider == provider }?.rows.map(\.id) ?? []
            return AccountUse.blocked(self.shell.accountUse.ids(provider, live: self.liveAgentPanes), all: all)
        }
        settings.accounts.onChanged = { [weak self] in
            guard let self else { return }
            Task { await self.shell.loadAccounts(self.channels) }
        }
    }
}
