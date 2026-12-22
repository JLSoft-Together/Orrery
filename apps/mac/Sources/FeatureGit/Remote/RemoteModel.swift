import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum RemoteTab: String, Sendable, Equatable, Hashable {
    case pr, issues
}

@MainActor
@Observable
public final class RemoteModel {
    public static let refreshInterval: TimeInterval = 60

    public private(set) var root = ""
    public private(set) var branch: String?
    public internal(set) var pr: RemoteLoad<PullRequest?> = .idle
    public internal(set) var closed: PullRequest?
    public internal(set) var ci: RemoteLoad<CiReport> = .idle
    public var tab: RemoteTab?
    public var method = MergeMethod.squash
    public var deleteBranch = true
    public internal(set) var merging = false
    public var note: GitNote?
    public var form: PrForm?
    public internal(set) var logName = ""
    public internal(set) var logJob: Int?
    public internal(set) var log: RemoteLoad<CiLog> = .idle
    public internal(set) var issues: RemoteLoad<[IssueRow]> = .idle
    public internal(set) var issue: RemoteLoad<IssueDetail> = .idle
    @ObservationIgnored public var mask: @Sendable (String) -> String = { $0 }
    @ObservationIgnored public var openWeb: (URL) -> Void = { _ in }
    @ObservationIgnored let channels: any Channels
    @ObservationIgnored let now: () -> Date
    @ObservationIgnored var seq = 0
    @ObservationIgnored var ciSeq = 0
    @ObservationIgnored var issueSeq = 0
    @ObservationIgnored var watching: String?
    @ObservationIgnored var loadedAt: Date?

    public init(channels: any Channels, now: @escaping () -> Date = { Date() }) {
        self.channels = channels
        self.now = now
    }

    public var current: PullRequest? { pr.value ?? nil }
    public var gate: MergeGate? { current.map(MergeGate.init) }
    public var canMerge: Bool { !merging && gate == .ready }
    public var canCreate: Bool { branch != nil && form == nil && pr == .ready(nil) }
    public var closedPr: PullRequest? { current.flatMap { MergeGate($0) == .closed ? $0 : nil } ?? closed }

    var core: CoreRepo { CoreRepo(channels: channels, cwd: root) }

    func request(_ channel: String, _ fields: [String: JSONValue], ask: Bool = true) async -> Result<JSONValue, CoreOpError> {
        var req = fields
        req["root"] = .string(root)
        return CoreRepo.settled(await core.call(channel, [.object(req)], ask: ask))
    }

    public func setRepo(root: String?, branch: String?) {
        let next = root ?? ""
        let head = branch.flatMap { $0.isEmpty ? nil : $0 }
        guard next != self.root || head != self.branch else { return }
        let old = (self.root, self.branch)
        let moved = next != self.root
        self.root = next
        self.branch = head
        seq += 1
        ciSeq += 1
        pr = .idle
        closed = nil
        ci = .idle
        note = nil
        form = nil
        merging = false
        logJob = nil
        log = .idle
        loadedAt = nil
        if moved {
            issueSeq += 1
            issues = .idle
            issue = .idle
        }
        release(root: old.0, branch: old.1)
        guard !next.isEmpty, head != nil else { return }
        Task { await load(ask: false) }
        if tab == .issues, moved { Task { await loadIssues() } }
    }

    private func release(root: String, branch: String?) {
        guard watching != nil, let branch, !root.isEmpty else { return }
        watching = nil
        let channels = self.channels
        Task { _ = await CoreRepo(channels: channels, cwd: root).call("ccm:gh-ci", [.object(["op": .string("unwatch"), "root": .string(root), "branch": .string(branch)])], ask: false) }
    }

    public func refreshIfDue() {
        guard branch != nil, !root.isEmpty, let loadedAt, now().timeIntervalSince(loadedAt) >= Self.refreshInterval else { return }
        Task { await load(ask: false) }
    }

    public func open(_ next: RemoteTab) async {
        tab = next
        switch next {
        case .pr: if current == nil { await load(ask: true) }
        case .issues: if issues.value == nil { await loadIssues() }
        }
    }

    public func close() {
        tab = nil
        if form?.creating != true { form = nil }
        logJob = nil
        log = .idle
        issueSeq += 1
        if issues == .loading { issues = .idle }
        issue = .idle
    }

    public func load(ask: Bool) async {
        guard let branch, !root.isEmpty else { return }
        let mine = seq
        loadedAt = now()
        if pr.value == nil { pr = .loading }
        let reply = await request("ccm:gh-pr", ["op": .string("find"), "head": .string(branch)], ask: ask)
        guard mine == seq else { return }
        switch reply {
        case .failure(let e):
            pr = .failed(e)
            ci = .idle
        case .success(let v):
            let found = PullRequest.parse(v["pr"])
            pr = .ready(found)
            if let found {
                closed = nil
                if found.headSha.isEmpty { ci = .idle } else { await loadCi(sha: found.headSha) }
            } else {
                ci = .idle
                let last = await request("ccm:gh-pr", ["op": .string("find"), "head": .string(branch), "closed": .bool(true)], ask: false)
                guard mine == seq else { return }
                if case .success(let v) = last { closed = PullRequest.parse(v["pr"]).flatMap { MergeGate($0) == .closed ? $0 : nil } }
            }
        }
    }

    func loadCi(sha: String) async {
        if ci.value == nil { ci = .loading }
        ciSeq += 1
        let mine = ciSeq
        let reply = await request("ccm:gh-ci", ["op": .string("status"), "sha": .string(sha)], ask: false)
        guard mine == ciSeq else { return }
        switch reply {
        case .success(let v):
            ci = .ready(CiReport.parse(v))
            await syncWatch()
        case .failure(let e):
            if ci.value == nil { ci = .failed(e) }
        }
    }

    private func syncWatch() async {
        guard let report = ci.value, let branch else { return }
        if report.state == .pending, !report.sha.isEmpty, watching != report.sha {
            watching = report.sha
            var req: [String: JSONValue] = ["op": .string("watch"), "branch": .string(branch), "sha": .string(report.sha)]
            if let n = current?.number { req["pr"] = .number(Double(n)) }
            _ = await request("ccm:gh-ci", req, ask: false)
        } else if report.state != .pending, watching != nil {
            watching = nil
            _ = await request("ccm:gh-ci", ["op": .string("unwatch"), "branch": .string(branch)], ask: false)
        }
    }

    public func receive(_ event: ChannelEvent) {
        let v = event.payload
        guard event.name == ChannelEventBridge.githubEvent, v["type"]?.string == "ci.done",
              v["root"]?.string.map(Self.trimmed) == Self.trimmed(root), v["branch"]?.string == branch else { return }
        let shown = [ci.value?.sha, current?.headSha].compactMap { $0 }.first { !$0.isEmpty }
        let done = v["sha"]?.string ?? ""
        guard let shown, done.isEmpty || done == shown else { return }
        watching = nil
        guard v["timedOut"]?.bool != true else { return }
        Task { await loadCi(sha: shown) }
    }

    static func trimmed(_ path: String) -> String {
        path.count > 1 && path.hasSuffix("/") ? String(path.dropLast()) : path
    }
}
