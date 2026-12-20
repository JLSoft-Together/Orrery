import CoreServices
import Foundation

public enum RepoWatchFilter {
    static let skipDirs: Set<String> = ["target", "node_modules", "build", "dist", ".gradle", ".next", ".idea", "DerivedData"]
    static let gitKeep: Set<String> = ["index", "HEAD", "refs"]

    public static func relevant(_ path: String, root: String) -> Bool {
        let base = root.hasSuffix("/") ? root : root + "/"
        guard path.hasPrefix(base) else { return false }
        let parts = path.dropFirst(base.count).split(separator: "/").map(String.init)
        guard let first = parts.first else { return false }
        if first == ".git" { return parts.count > 1 && gitKeep.contains(parts[1]) }
        return !parts.contains { skipDirs.contains($0) }
    }
}

public final class RepoWatchHandle: @unchecked Sendable {
    private let lock = NSLock()
    private var onCancel: (@Sendable () -> Void)?

    public init(_ onCancel: @escaping @Sendable () -> Void) {
        self.onCancel = onCancel
    }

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

public final class ManualRepoWatcher: RepoWatching, @unchecked Sendable {
    private let lock = NSLock()
    private var sinks: [Int: (root: String, fire: @Sendable () -> Void)] = [:]
    private var next = 0
    private var starts: [String] = []

    public init() {}

    public var started: [String] { lock.withLock { starts } }
    public var active: Int { lock.withLock { sinks.count } }

    public func fire(root: String? = nil) {
        let targets = lock.withLock { sinks.values.filter { root == nil || $0.root == root }.map(\.fire) }
        for t in targets { t() }
    }

    public func watch(root: String, onChange: @escaping @Sendable () -> Void) -> RepoWatchHandle? {
        let id: Int = lock.withLock {
            next += 1
            sinks[next] = (root, onChange)
            starts.append(root)
            return next
        }
        return RepoWatchHandle { [weak self] in
            guard let self else { return }
            self.lock.withLock { self.sinks[id] = nil }
        }
    }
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

public struct FSEventsRepoWatcher: RepoWatching {
    public var debounce: TimeInterval
    public var latency: TimeInterval

    public init(debounce: TimeInterval = 0.4, latency: TimeInterval = 0.1) {
        self.debounce = debounce
        self.latency = latency
    }

    public func watch(root: String, onChange: @escaping @Sendable () -> Void) -> RepoWatchHandle? {
        var isDir: ObjCBool = false
        guard FileManager.default.fileExists(atPath: root, isDirectory: &isDir), isDir.boolValue else { return nil }
        guard let resolved = realpath(root, nil) else { return nil }
        let real = String(cString: resolved)
        free(resolved)
        let queue = DispatchQueue(label: "orrery.repo-watch", qos: .utility)
        let debouncer = TickDebouncer(delay: debounce, queue: queue, fire: onChange)
        let box = Box(root: real, debouncer: debouncer)
        let retained = Unmanaged.passRetained(box)
        var ctx = FSEventStreamContext(version: 0, info: retained.toOpaque(), retain: nil, release: nil, copyDescription: nil)
        let callback: FSEventStreamCallback = { _, info, count, paths, _, _ in
            guard let info else { return }
            let box = Unmanaged<Box>.fromOpaque(info).takeUnretainedValue()
            let list = unsafeBitCast(paths, to: NSArray.self)
            for i in 0..<count {
                if let p = list[i] as? String, RepoWatchFilter.relevant(p, root: box.root) {
                    box.debouncer.poke()
                    return
                }
            }
        }
        let flags = UInt32(kFSEventStreamCreateFlagFileEvents | kFSEventStreamCreateFlagNoDefer | kFSEventStreamCreateFlagUseCFTypes)
        guard let stream = FSEventStreamCreate(nil, callback, &ctx, [real] as CFArray, FSEventStreamEventId(kFSEventStreamEventIdSinceNow), latency, flags) else {
            retained.release()
            return nil
        }
        FSEventStreamSetDispatchQueue(stream, queue)
        guard FSEventStreamStart(stream) else {
            FSEventStreamInvalidate(stream)
            FSEventStreamRelease(stream)
            retained.release()
            return nil
        }
        let handle = StreamRef(stream)
        return RepoWatchHandle {
            debouncer.cancel()
            FSEventStreamStop(handle.stream)
            FSEventStreamInvalidate(handle.stream)
            FSEventStreamRelease(handle.stream)
            retained.release()
        }
    }

    private final class Box: @unchecked Sendable {
        let root: String
        let debouncer: TickDebouncer
        init(root: String, debouncer: TickDebouncer) {
            self.root = root
            self.debouncer = debouncer
        }
    }

    private final class StreamRef: @unchecked Sendable {
        let stream: FSEventStreamRef
        init(_ stream: FSEventStreamRef) { self.stream = stream }
    }
}
