import Foundation
import Observation
import OrreryBridge
import OrreryUI

public struct PushCommit: Sendable, Equatable, Identifiable {
    public var hash: String
    public var subject: String
    public var id: String { hash }
}

public struct PushPreview: Sendable, Equatable {
    public var head: String
    public var local: String
    public var remotes: [String]
    public var remote: String
    public var branch: String
    public var hasUpstream: Bool
    public var exists: Bool
    public var commits: [PushCommit]
    public var more: Bool

    static func parse(_ v: JSONValue) -> PushPreview? {
        guard let local = v["local"]?.string, let remote = v["remote"]?.string, let branch = v["branch"]?.string else { return nil }
        return PushPreview(
            head: v["head"]?.string ?? "", local: local, remotes: v["remotes"]?.array?.compactMap(\.string) ?? [],
            remote: remote, branch: branch, hasUpstream: v["hasUpstream"]?.bool ?? false, exists: v["exists"]?.bool ?? false,
            commits: v["commits"]?.array?.compactMap { c in c["hash"]?.string.map { PushCommit(hash: $0, subject: c["subject"]?.string ?? "") } } ?? [],
            more: v["more"]?.bool ?? false
        )
    }
}

public struct SecretSpot: Sendable, Equatable {
    public var path: String
    public var line: Int
    public var kind: String
}

public struct SecretStop: Sendable, Equatable {
    public var spots: [SecretSpot]
    public var truncated: Bool
    public var scanFailed: Bool { spots.isEmpty }
}

public struct PushForm: Sendable, Equatable {
    public var root: String
    public var reference: String
    public var remote = ""
    public var branch = ""
    public var preview: PushPreview?
    public var previewError: CoreOpError?
    public var loading = true
    public var busy = false
    public var scanning = false
    public var setUpstream = false
    public var upstreamTouched = false
    public var typed = false
    public var failure: CoreOpError?
    public var blocked: SecretStop?
    public var accounts: PushAccounts?
    public var savingAccount = false

    public var current: PushPreview? {
        guard let p = preview, !loading, p.remote == remote, p.branch == branch else { return nil }
        return p
    }

    public var badName: Bool { (preview != nil || typed) && !GitRefName.isValid(branch) }
    var ready: Bool { !busy && !savingAccount && !badName && current.map { !$0.commits.isEmpty || !$0.exists } == true }
    public var canPush: Bool { blocked == nil && ready }
    public var canPushAnyway: Bool { blocked != nil && ready && current?.head.isEmpty == false }
    public var target: String { remote + "/" + branch }
    public var upToDate: Bool { current.map { $0.commits.isEmpty && $0.exists } == true }

    public var command: String? {
        guard let p = preview, !badName else { return nil }
        let from = p.head.isEmpty ? "refs/heads/\(p.local)" : String(p.head.prefix(8))
        return "git push --porcelain \(remote) \(from):refs/heads/\(branch)"
    }
}

@MainActor
@Observable
public final class GitPushModel {
    public internal(set) var form: PushForm?
    public var notice: GitNote?
    @ObservationIgnored public var scanSecrets: @MainActor () -> Bool = { true }
    @ObservationIgnored public var onPushed: (@MainActor () -> Void)?
    @ObservationIgnored let core: CoreRepo
    @ObservationIgnored var seq = 0
    @ObservationIgnored var opened = 0
    @ObservationIgnored var accountSeq = 0
    @ObservationIgnored var accountTask: Task<Void, Never>?
    @ObservationIgnored var typing: Task<Void, Never>?
    @ObservationIgnored var typingDelay: Duration = .milliseconds(250)

    public init(core: CoreRepo) {
        self.core = core
    }

    public func open(root: String, reference: String) async {
        guard form?.busy != true else { return }
        opened += 1
        notice = nil
        form = PushForm(root: root, reference: reference)
        await preview(remote: nil, branch: nil)
    }

    public func close() {
        guard form?.busy != true else { return }
        typing?.cancel()
        seq += 1
        form = nil
    }

    public func pickRemote(_ remote: String) async {
        guard var f = form, f.remote != remote, !f.busy else { return }
        typing?.cancel()
        f.remote = remote
        f.failure = nil
        f.blocked = nil
        form = f
        await preview(remote: remote, branch: GitRefName.isValid(f.branch) ? f.branch : nil)
    }

    public func typeBranch(_ text: String) {
        guard var f = form, f.branch != text, !f.busy else { return }
        typing?.cancel()
        seq += 1
        f.branch = text
        f.typed = true
        f.failure = nil
        f.blocked = nil
        f.loading = GitRefName.isValid(text)
        form = f
        guard f.loading else { return }
        let delay = typingDelay
        typing = Task { [weak self] in
            try? await Task.sleep(for: delay)
            guard !Task.isCancelled, let self, let f = self.form else { return }
            await self.preview(remote: f.remote.isEmpty ? nil : f.remote, branch: f.branch)
        }
    }

    public func toggleUpstream() {
        guard form?.busy == false else { return }
        form?.setUpstream.toggle()
        form?.upstreamTouched = true
    }

    public func back() async {
        guard let f = form, !f.busy else { return }
        form?.blocked = nil
        await preview(remote: f.remote, branch: f.branch)
    }

    func preview(remote: String?, branch: String?) async {
        guard var f = form else { return }
        seq += 1
        let mine = seq
        f.loading = true
        form = f
        var req: [String: JSONValue] = ["root": .string(f.root), "ref": .string(f.reference)]
        if let remote { req["remote"] = .string(remote) }
        if let branch { req["branch"] = .string(branch) }
        let reply = CoreRepo.settled(await core.call("ccm:git-push-preview", [.object(req)]))
        guard mine == seq, var now = form else { return }
        now.loading = false
        switch reply {
        case .success(let v):
            guard let p = PushPreview.parse(v) else {
                now.previewError = CoreOpError("failed")
                break
            }
            if remote == nil { now.remote = p.remote }
            if branch == nil, now.branch.isEmpty || remote == nil { now.branch = p.branch }
            if !now.upstreamTouched { now.setUpstream = !p.hasUpstream }
            now.preview = p
            now.previewError = nil
        case .failure(let e):
            now.preview = nil
            now.previewError = e
        }
        form = now
        if now.preview != nil, now.accounts?.remote != now.remote { accountTask = Task { [weak self] in await self?.loadAccounts() } }
    }

    public func submit() async {
        guard form?.canPush == true else { return }
        await push(scan: scanSecrets())
    }

    public func submitAnyway() async {
        guard form?.canPushAnyway == true else { return }
        form?.blocked = nil
        await push(scan: false)
    }

    private func push(scan: Bool) async {
        guard var f = form, let p = f.current else { return }
        f.busy = true
        f.scanning = scan
        f.failure = nil
        form = f
        let mine = opened
        var req: [String: JSONValue] = [
            "root": .string(f.root), "ref": .string(f.reference), "remote": .string(p.remote), "branch": .string(p.branch),
            "setUpstream": .bool(f.setUpstream), "scan": .bool(scan),
        ]
        if !p.head.isEmpty { req["head"] = .string(p.head) }
        let reply = await core.call("ccm:git-push", [.object(req)])
        guard mine == opened, form != nil else { return }
        form?.busy = false
        form?.scanning = false
        if case .success(let v) = reply, v["ok"]?.bool == false, v["error"]?.string == "secrets" {
            let spots = v["hits"]?.array?.map {
                SecretSpot(path: $0["path"]?.string ?? "", line: Int($0["line"]?.number ?? 0), kind: $0["kind"]?.string ?? "other")
            } ?? []
            form?.blocked = SecretStop(spots: spots, truncated: v["truncated"]?.bool ?? false)
            return
        }
        switch CoreRepo.settled(reply) {
        case .success(let v):
            let key = v["detail"]?.string == nil ? "git.m2.push.done" : "git.m2.push.doneNoUpstream"
            notice = GitNote(text: L.f(key, f.target), error: false)
            form = nil
            onPushed?()
        case .failure(let e):
            if !e.cancelled { form?.failure = e }
            await preview(remote: p.remote, branch: p.branch)
        }
    }

    public static func errorText(_ e: CoreOpError, name: String) -> String {
        if e.code == "account" { return L.s("git.m2b.push.accountFailed") }
        let known = ["denied", "gone", "stale", "invalid", "exists", "no-upstream", "non-ff", "remote-rejected", "no-remote", "auth", "timeout", "unavailable", "conflict"]
        let key = "git.m2.push.error." + (known.contains(e.code) ? e.code : "failed")
        let text = L.f(key, name)
        guard let detail = e.detail else { return text }
        return text + " " + detail
    }
}
