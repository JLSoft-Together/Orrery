import AppKit
import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum LogEmpty: Sendable, Equatable {
    case none, filtered, repo
}

public enum LogBranches: Sendable, Equatable {
    case idle, loading, failed
    case found([String])
}

@MainActor
@Observable
public final class GitLogModel {
    public let repo: String
    public internal(set) var snap = GitLogSnapshot.empty
    public internal(set) var rows: [GitLogRow] = []
    public internal(set) var shown: GitCommitFile?
    public internal(set) var selectedPath: String?
    public internal(set) var diffFull = false
    public internal(set) var diffPhase: LogDiffPhase = .idle
    public internal(set) var diffItems: [DiffViewItem] = []
    public internal(set) var diffSplit: DiffSplit = .empty
    public internal(set) var diffInline: DiffInline = .empty
    public internal(set) var diffLayout: DiffLayoutMode = .inline
    public internal(set) var currentBlock = 0
    public internal(set) var branches: LogBranches = .idle
    public internal(set) var copied: String?
    public var previewOpen: Bool { didSet { defaults.set(previewOpen, forKey: Keys.preview) } }
    public var popupBlock: Int?
    public var note: GitNote?
    public let refsModel: GitLogRefsModel
    public let rangeModel: GitRangeModel
    public internal(set) var logPicture: ChangePicture?
    public let push: GitPushModel?
    public let remote: RemoteModel?
    public let worktrees: WorktreeModel?
    @ObservationIgnored public var unsaved: (@MainActor (String) -> Bool)?
    @ObservationIgnored public var openCurrent: ((String) -> Void)?
    @ObservationIgnored public var onStop: (() -> Void)?
    @ObservationIgnored let engine: GitLogEngine
    @ObservationIgnored let defaults: UserDefaults
    @ObservationIgnored var debounce: Task<Void, Never>?
    @ObservationIgnored var needFull = true
    @ObservationIgnored var wantPath: String?
    @ObservationIgnored var diffToken = 0
    @ObservationIgnored var diffText = ""
    @ObservationIgnored public var mask: @Sendable (String) -> String = { $0 }
    @ObservationIgnored var diffExpanded: Set<String> = []
    @ObservationIgnored var branchToken = 0
    @ObservationIgnored var started = false
    @ObservationIgnored var loadedKey: String?
    @ObservationIgnored var pendingFull = false
    @ObservationIgnored let watcher: any RepoWatching
    @ObservationIgnored var watchHandle: RepoWatchHandle?
    @ObservationIgnored var watchTask: Task<Void, Never>?
    @ObservationIgnored var watchRoot: String?
    @ObservationIgnored public internal(set) var visible = true

    enum Keys {
        static let preview = "ccm.mac.log.v1.preview"
        static let layout = "ccm.mac.log.v1.layout"
    }

    public init(repo: String, defaults: UserDefaults = .standard, watcher: any RepoWatching = NoRepoWatcher(), ops: any GitBranchOperating = ProcessGitSource(timeout: 15), channels: (any Channels)? = nil, git: any GitSource = ProcessGitSource(), ranges: any GitRangeReading = ProcessGitSource(timeout: 15)) {
        self.repo = repo
        self.defaults = defaults
        self.watcher = watcher
        refsModel = GitLogRefsModel(defaults: defaults, ops: ops)
        engine = GitLogEngine(cwd: repo)
        rangeModel = GitRangeModel(source: ranges)
        push = channels.map { GitPushModel(core: CoreRepo(channels: $0, cwd: repo)) }
        remote = channels.map { RemoteModel(channels: $0) }
        worktrees = channels.map { WorktreeModel(channels: $0, git: git) }
        previewOpen = defaults.object(forKey: Keys.preview) as? Bool ?? true
        diffLayout = DiffLayoutMode(rawValue: defaults.string(forKey: Keys.layout) ?? "") ?? .inline
        refsModel.log = self
        push?.onPushed = { [weak self] in
            self?.reload()
            Task { await self?.remote?.load(ask: false) }
        }
        worktrees?.onChanged = { [weak self] in self?.reload() }
    }

    public var selected: String? { snap.selected }
    public var filters: GitLogFilters { snap.filters }
    public var flat: Bool { snap.mode == "flat" }
    public var headHash: String? { snap.head?.hash }
    public var detail: GitCommitDetail? { snap.detail?.ok == true ? snap.detail : nil }
    public var files: [GitCommitFile] { detail?.files ?? [] }
    public var selectedIndex: Int? { rows.firstIndex { $0.hash == snap.selected } }
    public var fatal: String? { rows.isEmpty && !snap.loading ? snap.error : nil }
    public var diffOpen: Bool { shown != nil && (previewOpen || diffFull) }

    public var empty: LogEmpty {
        if snap.loading || !rows.isEmpty { return .none }
        return snap.filters.hasAny ? .filtered : .repo
    }

    public var hasNewer: Bool { (selectedIndex ?? 0) > 0 }
    public var hasOlder: Bool { selectedIndex.map { $0 < rows.count - 1 || snap.more } ?? false }
    public var rootCommit: Bool { detail.map { ($0.parents ?? []).isEmpty } ?? false }

    public var shownIndex: Int { files.firstIndex { $0.path == shown?.path } ?? 0 }

    public func start() {
        guard !started else { return }
        started = true
        drive(engine.start())
    }

    public func stop() {
        debounce?.cancel()
        drive(engine.dispose())
        started = false
        stopWatch()
        remote?.setRepo(root: nil, branch: nil)
        onStop?()
        onStop = nil
    }

    deinit {
        watchTask?.cancel()
    }

    public func reload() { drive(engine.reload()) }

    public var pushReference: String? {
        if let t = refsModel.target, t.refKind == "local" { return t.ref }
        return snap.head?.branch.flatMap { $0.isEmpty ? nil : "refs/heads/\($0)" }
    }

    public func openPush() async {
        guard let push, let root = snap.root, let reference = pushReference else {
            push?.notice = GitNote(text: L.s("git.m2.push.noBranch"), error: true)
            return
        }
        await push.open(root: root, reference: reference)
    }

    public func refreshIfMoved() {
        remote?.refreshIfDue()
        drive(engine.refreshIfMoved())
    }

    public func setFilters(_ patch: [String: Any]) { drive(engine.setFilters(patch)) }

    public func clearFilters() { setFilters(GitLogFilters.clearPatch) }

    public func revealCommit(_ hash: String) { drive(engine.reveal(hash)) }

    public func select(_ hash: String?) {
        guard hash != snap.selected else { return }
        branches = .idle
        drive(engine.select(hash))
    }

    public func rowAppeared(_ hash: String) {
        guard snap.more, !snap.loadingMore, !snap.loading, rows.suffix(GitLogMetrics.loadMoreAhead).contains(where: { $0.hash == hash }) else { return }
        drive(engine.loadMore())
    }

    func drive(_ cmds: [GitLogCmd]) {
        for cmd in cmds {
            switch cmd.kind {
            case .debounce:
                debounce?.cancel()
                let ms = cmd.ms
                debounce = Task { [weak self] in
                    try? await Task.sleep(for: .milliseconds(ms))
                    guard !Task.isCancelled, let self else { return }
                    self.drive(self.engine.debounceFired())
                }
            case .cancelDebounce:
                debounce?.cancel()
            case .refs, .page, .commit:
                execute(cmd)
            case .watch:
                watchRoot = cmd.root
                startWatch()
            case .unwatch:
                if cmd.root == nil || cmd.root == watchRoot { watchRoot = nil }
                stopWatch()
            }
        }
        sync()
    }

    private func execute(_ cmd: GitLogCmd) {
        Task { [weak self] in
            let reply = await Task.detached(priority: .userInitiated) { GitLogEngine.run(cmd) }.value
            self?.finish(cmd, reply: reply)
        }
    }

    private func finish(_ cmd: GitLogCmd, reply: String) {
        let next: [GitLogCmd]
        switch cmd.kind {
        case .refs: next = engine.onRefs(cmd, reply: reply)
        case .page:
            if !cmd.append { needFull = true }
            next = engine.onPage(cmd, reply: reply)
        case .commit: next = engine.onCommit(cmd, reply: reply)
        default: next = []
        }
        drive(next)
    }

    func sync() {
        let s = engine.snapshot()
        let before = rows.count
        if needFull || s.count < before {
            rows = s.count > 0 ? engine.rows(0..<s.count) : []
            needFull = false
        } else if s.count > before {
            rows.append(contentsOf: engine.rows(before..<s.count))
        }
        snap = s
        refsModel.snapshotChanged(s)
        if let root = s.root, let head = s.head {
            remote?.setRepo(root: root, branch: head.branch)
            worktrees?.setRepo(root)
            rangeModel.setRoot(root)
        }
        if s.selected == nil {
            shown = nil
            diffFull = false
            selectedPath = nil
            diffPhase = .idle
            loadedKey = nil
        } else {
            syncDetail()
        }
    }
}
