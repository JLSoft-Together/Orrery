import Foundation

public enum RepoWatchFilter {
    static let skipDirs: Set<String> = [
        "target", "node_modules", "build", "dist", ".gradle", ".next", ".idea", "DerivedData",
        ".build", "Pods", ".venv", "venv", "__pycache__", ".dart_tool", ".swiftpm", ".cache", ".turbo", "coverage", "out",
    ]
    static let gitKeep: Set<String> = ["index", "HEAD", "refs", "packed-refs", "MERGE_HEAD", "CHERRY_PICK_HEAD", "REBASE_HEAD", "rebase-merge", "rebase-apply"]
    static let commonKeep: Set<String> = ["refs", "packed-refs"]

    public static func relevant(_ path: String, root: String) -> Bool {
        let top = root.hasSuffix("/") ? String(root.dropLast()) : root
        return relevant(path, in: RepoLocation(top: top, gitDir: top + "/.git", commonDir: top + "/.git"))
    }

    public static func relevant(_ path: String, in loc: RepoLocation) -> Bool {
        if let rest = tail(path, under: loc.gitDir) { return keeps(rest, gitKeep) }
        if loc.commonDir != loc.gitDir, let rest = tail(path, under: loc.commonDir) { return keeps(rest, commonKeep) }
        guard let rest = tail(path, under: loc.top) else { return false }
        let parts = rest.split(separator: "/").map(String.init)
        guard let first = parts.first, first != ".git" else { return false }
        return !parts.contains { skipDirs.contains($0) }
    }

    static func tail(_ path: String, under base: String) -> Substring? {
        let prefix = base.hasSuffix("/") ? base : base + "/"
        guard path.hasPrefix(prefix) else { return nil }
        return path.dropFirst(prefix.count)
    }

    static func keeps(_ rest: Substring, _ names: Set<String>) -> Bool {
        guard let first = rest.split(separator: "/").first else { return false }
        return names.contains(String(first))
    }
}

final class WatchFlag: @unchecked Sendable {
    private let lock = NSLock()
    private var on = true
    var active: Bool { lock.withLock { on } }
    func deactivate() { lock.withLock { on = false } }
}

public final class RepoWatchHandle: @unchecked Sendable {
    private let lock = NSLock()
    private let flag: WatchFlag
    private var onCancel: (@Sendable () -> Void)?

    public init(_ onCancel: @escaping @Sendable () -> Void) {
        self.flag = WatchFlag()
        self.onCancel = onCancel
    }

    init(flag: WatchFlag, _ onCancel: @escaping @Sendable () -> Void) {
        self.flag = flag
        self.onCancel = onCancel
    }

    public var isActive: Bool { flag.active }

    public func cancel() {
        lock.lock()
        let block = onCancel
        onCancel = nil
        lock.unlock()
        block?()
    }

    deinit { cancel() }
}

public protocol RepoWatching: Sendable {
    func watch(root: String, onChange: @escaping @Sendable () -> Void) -> RepoWatchHandle?
}

public struct NoRepoWatcher: RepoWatching {
    public init() {}
    public func watch(root: String, onChange: @escaping @Sendable () -> Void) -> RepoWatchHandle? { nil }
}

public final class TickDebouncer: @unchecked Sendable {
    private let delay: TimeInterval
    private let maxDelay: TimeInterval
    private let queue: DispatchQueue
    private let fire: @Sendable () -> Void
    private var item: DispatchWorkItem?
    private var first: DispatchTime?

    public init(delay: TimeInterval = 0.4, maxDelay: TimeInterval = 2, queue: DispatchQueue, fire: @escaping @Sendable () -> Void) {
        self.delay = delay
        self.maxDelay = maxDelay
        self.queue = queue
        self.fire = fire
    }

    public func poke() {
        queue.async { [self] in
            let now = DispatchTime.now()
            let start = first ?? now
            first = start
            item?.cancel()
            let elapsed = Double(now.uptimeNanoseconds - start.uptimeNanoseconds) / 1e9
            let wait = max(0, min(delay, maxDelay - elapsed))
            let work = DispatchWorkItem { [self] in
                first = nil
                item = nil
                fire()
            }
            item = work
            queue.asyncAfter(deadline: now + wait, execute: work)
        }
    }

    public func cancel() {
        queue.async { [self] in
            item?.cancel()
            item = nil
            first = nil
        }
    }
}
