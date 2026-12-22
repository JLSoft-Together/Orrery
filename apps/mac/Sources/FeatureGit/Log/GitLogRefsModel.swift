import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum LogRefBusy: String, Sendable, Equatable {
    case fetch, update, delete, create
}

public struct LogNewBranch: Sendable, Equatable {
    public var base: String
    public var baseLabel: String
    public var name = ""
    public var checkout = false
}

public enum LogRefsPrefs {
    public static let open = "ccm.mac.log.v1.refsOpen"
    public static let view = "ccm.mac.log.v1.refsView"
    public static let favorites = "ccm.mac.log.v1.favorites"
    public static let maxFavorites = 200

    public static func readView(_ defaults: UserDefaults) -> (group: Bool, tags: Bool) {
        let v = (defaults.string(forKey: view)?.data(using: .utf8)).flatMap { try? JSONSerialization.jsonObject(with: $0) as? [String: Any] } ?? [:]
        return (v["group"] as? Bool != false, v["tags"] as? Bool != false)
    }

    public static func writeView(_ defaults: UserDefaults, group: Bool, tags: Bool) {
        defaults.set("{\"group\":\(group),\"tags\":\(tags)}", forKey: view)
    }

    public static func readFavorites(_ defaults: UserDefaults, repo: String, local: [GitLogRef]) -> Set<String> {
        let all = (defaults.string(forKey: favorites)?.data(using: .utf8)).flatMap { try? JSONSerialization.jsonObject(with: $0) as? [String: [String]] }
        if let mine = all?[repo] { return Set(mine) }
        return Set(local.map(\.ref).filter { $0 == "refs/heads/main" || $0 == "refs/heads/master" })
    }

    public static func writeFavorites(_ defaults: UserDefaults, repo: String, _ favs: Set<String>) {
        var all = (defaults.string(forKey: favorites)?.data(using: .utf8)).flatMap { try? JSONSerialization.jsonObject(with: $0) as? [String: [String]] } ?? [:]
        all[repo] = Array(favs.sorted().prefix(maxFavorites))
        if let data = try? JSONSerialization.data(withJSONObject: all, options: [.sortedKeys]), let text = String(data: data, encoding: .utf8) {
            defaults.set(text, forKey: favorites)
        }
    }
}

@MainActor
@Observable
public final class GitLogRefsModel {
    public var open: Bool { didSet { defaults.set(open, forKey: LogRefsPrefs.open) } }
    public var filter = ""
    public var collapsed: Set<String> = []
    public var selectedID: String?
    public var searching = false
    public internal(set) var group: Bool
    public internal(set) var tags: Bool
    public internal(set) var favorites: Set<String> = []
    public internal(set) var busy: LogRefBusy?
    public var notice: GitNote?
    public var newBranch: LogNewBranch?
    public var confirmDelete: LogRefNode?
    public var menuOpen = false
    @ObservationIgnored weak var log: GitLogModel?
    @ObservationIgnored let defaults: UserDefaults
    @ObservationIgnored let ops: any GitBranchOperating
    @ObservationIgnored var favRoot: String?
    @ObservationIgnored var branchBeforeCompare: String?
    @ObservationIgnored var revealName: String?
    @ObservationIgnored public var mask: @Sendable (String) -> String = { $0 }
    @ObservationIgnored var nodeCache: (key: NodesKey, nodes: [LogRefNode])?
    @ObservationIgnored private(set) var nodeBuilds = 0

    public init(defaults: UserDefaults, ops: any GitBranchOperating) {
        self.defaults = defaults
        self.ops = ops
        open = defaults.object(forKey: LogRefsPrefs.open) as? Bool ?? true
        let v = LogRefsPrefs.readView(defaults)
        group = v.group
        tags = v.tags
    }

    var refs: GitLogRefs? { log?.snap.refs }
    var root: String { log?.snap.root ?? log?.repo ?? "" }
    var headBranch: String? { log?.snap.head?.branch }

    public var options: LogRefOptions { LogRefOptions(favorites: favorites, group: group, tags: tags) }

    struct NodesKey: Equatable {
        var refs: GitLogRefs
        var head: String?
        var filter: String
        var opts: LogRefOptions
    }

    public var nodes: [LogRefNode] {
        guard let refs else { return [] }
        let key = NodesKey(refs: refs, head: headBranch, filter: filter, opts: options)
        if let hit = nodeCache, hit.key == key { return hit.nodes }
        let built = LogRefTree.build(refs, headBranch: key.head, filter: key.filter, opts: key.opts)
        nodeBuilds += 1
        nodeCache = (key, built)
        return built
    }

    public var selected: LogRefNode? {
        guard let id = selectedID else { return nil }
        return LogRefTree.find(nodes, id: id)
    }

    public var target: LogRefNode? { selected.flatMap { $0.isRef ? $0 : nil } }
    public var canWrite: Bool { busy == nil && !root.isEmpty }
    public var canUpdate: Bool { canWrite && target?.refKind == "local" && target?.tracked == true }
    public var canDelete: Bool { canWrite && target?.refKind == "local" && target?.current == false }
    public var canCompare: Bool { target?.isBranch == true && target?.current == false }
    public var filtering: Bool { !filter.trimmingCharacters(in: .whitespaces).isEmpty }

    public var expanded: Set<String> {
        filtering ? Set(LogRefTree.expandableIDs(nodes)) : Set(LogRefTree.expandableIDs(nodes)).subtracting(collapsed)
    }

    public func setExpanded(_ next: Set<String>) {
        guard !filtering else { return }
        collapsed = Set(LogRefTree.expandableIDs(nodes)).subtracting(next)
    }

    public var branchFilter: String? { log?.filters.branch.flatMap { $0.isEmpty ? nil : $0 } }

    public var pickedID: String? {
        guard let b = branchFilter else { return nil }
        return b == "HEAD" ? "head" : "r:" + b
    }

    public func refsChanged() {
        let r = root
        guard !r.isEmpty, let refs else { return }
        if favRoot != r {
            favRoot = r
            favorites = LogRefsPrefs.readFavorites(defaults, repo: r, local: refs.local)
        }
        if let id = selectedID, LogRefTree.find(nodes, id: id) == nil { selectedID = nil }
    }

    public func snapshotChanged(_ snap: GitLogSnapshot) {
        refsChanged()
        guard let name = revealName, let done = snap.revealed else { return }
        revealName = nil
        if !done { notice = GitNote(text: L.f("log.branches.notLoaded", name), error: true) }
    }

    public func select(_ id: String?) {
        guard id != selectedID else { return }
        selectedID = id
        guard let id, let node = LogRefTree.find(nodes, id: id) else { return }
        if node.kind == .head { pick(ref: "HEAD", toggle: false) } else if node.isRef { pick(ref: node.ref, toggle: false) }
    }

    public func activate(_ node: LogRefNode) {
        switch node.kind {
        case .head: pick(ref: "HEAD", toggle: true)
        case .ref: pick(ref: node.ref, toggle: true)
        default: toggleCollapsed(node.id)
        }
    }

    func pick(ref: String, toggle: Bool) {
        let same = branchFilter == ref
        if same && !toggle { return }
        let next: Any = same ? NSNull() : ref
        log?.setFilters(["branch": next, "notRef": NSNull()])
    }

    public func toggleCollapsed(_ id: String) {
        if collapsed.contains(id) { collapsed.remove(id) } else { collapsed.insert(id) }
    }

    public func expandAll() { collapsed = [] }

    public func collapseAll() { collapsed = Set(LogRefTree.expandableIDs(nodes)) }

    public func setGroup(_ on: Bool) {
        group = on
        LogRefsPrefs.writeView(defaults, group: group, tags: tags)
    }

    public func setTags(_ on: Bool) {
        tags = on
        LogRefsPrefs.writeView(defaults, group: group, tags: tags)
    }

    public func toggleFavorite() {
        guard let t = target, t.isBranch else { return }
        if favorites.contains(t.ref) { favorites.remove(t.ref) } else { favorites.insert(t.ref) }
        LogRefsPrefs.writeFavorites(defaults, repo: root, favorites)
    }

    public func compare() {
        guard canCompare, let t = target, let log else { return }
        if (log.filters.notRef ?? "").isEmpty { branchBeforeCompare = branchFilter }
        let head = headBranch.map { "refs/heads/\($0)" } ?? "HEAD"
        log.setFilters(["branch": t.ref, "notRef": head])
    }

    public func swapCompare() {
        guard let log, let a = log.filters.branch, let b = log.filters.notRef, !b.isEmpty else { return }
        log.setFilters(["branch": b, "notRef": a])
    }

    public func clearCompare() {
        let back: Any = branchBeforeCompare ?? NSNull()
        log?.setFilters(["branch": back, "notRef": NSNull()])
        branchBeforeCompare = nil
    }

    public func navigate() {
        guard let t = target, let refs, let log else { return }
        let hash = (refs.local + refs.remotes.flatMap(\.refs) + refs.tags).first { $0.ref == t.ref }?.hash
        guard let hash, !hash.isEmpty else {
            notice = GitNote(text: L.f("log.branches.notLoaded", t.name), error: true)
            return
        }
        revealName = t.name
        log.revealCommit(hash)
    }

    public func askNewBranch() {
        guard canWrite else { return }
        if let t = target, t.isBranch {
            newBranch = LogNewBranch(base: t.ref, baseLabel: t.name)
        } else if let c = log?.selected {
            newBranch = LogNewBranch(base: c, baseLabel: String(c.prefix(8)))
        } else {
            newBranch = LogNewBranch(base: "HEAD", baseLabel: "HEAD")
        }
    }

    public func askDelete() {
        guard canDelete, let t = target else { return }
        confirmDelete = t
    }

    public func fetch() async {
        guard canWrite else { return }
        await run(.fetch, ok: L.s("log.branches.done.fetched"), name: "") { [ops, root] in try await ops.fetch(repo: root) }
    }

    public func update() async {
        guard canUpdate, let t = target else { return }
        if t.current, blockedByUnsaved() { return }
        await run(.update, ok: L.f("log.branches.done.updated", t.name), name: t.name) { [ops, root] in
            try await ops.updateBranch(repo: root, name: t.name, current: t.current)
        }
    }

    public func confirmDeletion() async {
        guard let t = confirmDelete else { return }
        confirmDelete = nil
        guard canWrite else { return }
        await run(.delete, ok: L.f("log.branches.done.deleted", t.name), name: t.name) { [ops, root] in
            try await ops.deleteBranch(repo: root, name: t.name)
        }
    }

    public func submitNewBranch() async {
        guard let ask = newBranch, canWrite else { return }
        let name = ask.name.trimmingCharacters(in: .whitespaces)
        guard GitRefName.isValid(name) else {
            notice = GitNote(text: L.s("log.branches.error.invalidName"), error: true)
            return
        }
        newBranch = nil
        let done = ask.checkout ? "log.branches.done.createdSwitched" : "log.branches.done.created"
        await run(.create, ok: L.f(done, name), name: name) { [ops, root] in
            try await ops.createBranch(repo: root, name: name, base: ask.base, checkout: ask.checkout)
        }
    }

    func run(_ kind: LogRefBusy, ok: String, name: String, _ op: @escaping @Sendable () async throws -> Void) async {
        busy = kind
        do {
            try await op()
            notice = GitNote(text: ok, error: false)
        } catch let e as GitError {
            notice = GitNote(text: Self.message(e, name: name, mask: mask), error: true)
        } catch {
            notice = GitNote(text: L.s("log.branches.error.failed"), error: true)
        }
        busy = nil
        log?.reload()
    }

    static func message(_ e: GitError, name: String, mask: (String) -> String = { $0 }) -> String {
        switch e {
        case .rejected(let detail): [L.f("log.branches.error.rejected", name), mask(detail)].filter { !$0.isEmpty }.joined(separator: " - ")
        case .invalidName: L.s("log.branches.error.invalidName")
        case .timedOut: L.s("log.branches.error.timedOut")
        default: L.s("log.branches.error.failed")
        }
    }
}
