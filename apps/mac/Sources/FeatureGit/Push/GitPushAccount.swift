import Foundation
import OrreryBridge
import OrreryUI

public struct PushAccount: Sendable, Equatable, Identifiable {
    public var id: String
    public var label: String

    static func parse(_ v: JSONValue) -> PushAccount? {
        v["id"]?.string.map { PushAccount(id: $0, label: v["login"]?.string ?? $0) }
    }
}

public struct PushAccounts: Sendable, Equatable {
    public static let auto = "auto"
    public static let system = "system"

    public var remote: String
    public var slug: String
    public var choice: String
    public var account: PushAccount?
    public var access: String
    public var accounts: [PushAccount]

    public func title(of choice: String) -> String {
        switch choice {
        case Self.auto:
            if self.choice == Self.auto, let account { return L.f("git.m2b.push.accountAutoAs", account.label) }
            return L.s("git.m2b.push.accountAuto")
        case Self.system: return L.s("git.m2b.push.accountSystem")
        default: return accounts.first { $0.id == choice }?.label ?? choice
        }
    }

    public var warning: String? {
        guard choice != Self.system else { return nil }
        switch (account, access) {
        case (nil, "none"): return L.f("git.m2b.push.noteNobody", slug)
        case (let a?, "none"): return L.f("git.m2b.push.noteNone", a.label, slug)
        case (let a?, "read"): return L.f("git.m2b.push.noteRead", a.label, slug)
        default: return nil
        }
    }
}

extension GitPushModel {
    func loadAccounts() async {
        guard let f = form, !f.remote.isEmpty else { return }
        accountSeq += 1
        let mine = accountSeq
        let remote = f.remote
        if f.accounts?.remote != remote { form?.accounts = nil }
        let repo = await core.channels.call("ccm:gh-repo-account", [.object(["root": .string(f.root), "remote": .string(remote)])])
        guard mine == accountSeq, form?.remote == remote else { return }
        guard case .success(let v) = repo, v["github"]?.bool == true else {
            form?.accounts = nil
            return
        }
        let list = await core.channels.call("ccm:gh-accounts", [])
        guard mine == accountSeq, form?.remote == remote else { return }
        var accounts: [PushAccount] = []
        if case .success(let l) = list { accounts = l["accounts"]?.array?.compactMap(PushAccount.parse) ?? [] }
        guard !accounts.isEmpty else {
            form?.accounts = nil
            return
        }
        form?.accounts = PushAccounts(
            remote: remote, slug: (v["owner"]?.string ?? "") + "/" + (v["repo"]?.string ?? ""),
            choice: v["choice"]?.string ?? PushAccounts.auto, account: v["account"].flatMap(PushAccount.parse),
            access: v["access"]?.string ?? "", accounts: accounts
        )
    }

    public func pickAccount(_ choice: String) async {
        guard let f = form, !f.busy, !f.savingAccount, f.accounts?.choice != choice else { return }
        let mine = opened
        form?.savingAccount = true
        form?.failure = nil
        let reply = await core.channels.call("ccm:gh-repo-account-set", [.object(["root": .string(f.root), "choice": .string(choice)])])
        guard mine == opened, form != nil else { return }
        form?.savingAccount = false
        if case .success(.bool(true)) = reply {
            await loadAccounts()
        } else {
            form?.failure = CoreOpError("account")
        }
    }
}
