import CoreServices
import Foundation

public struct FSEventsRepoWatcher: RepoWatching {
    public let debounce: TimeInterval
    public let latency: TimeInterval
    let hub: RepoWatchHub

    public init(debounce: TimeInterval = 0.4, latency: TimeInterval = 0.1, resolve: @escaping @Sendable (String) -> RepoLocation? = { RepoLocation.resolve($0) }) {
        self.debounce = debounce
        self.latency = latency
        self.hub = RepoWatchHub(debounce: debounce, latency: latency, resolve: resolve)
    }

    public var streamCount: Int { hub.counts().streams }
    public var subscriberCount: Int { hub.counts().subscribers }

    public func watch(root: String, onChange: @escaping @Sendable () -> Void) -> RepoWatchHandle? {
        var isDir: ObjCBool = false
        guard !root.isEmpty, FileManager.default.fileExists(atPath: root, isDirectory: &isDir), isDir.boolValue else { return nil }
        return hub.subscribe(root: root, onChange: onChange)
    }
}

final class RepoWatchHub: @unchecked Sendable {
    let queue = DispatchQueue(label: "orrery.repo-watch", qos: .utility)
    let debounce: TimeInterval
    let latency: TimeInterval
    let resolve: @Sendable (String) -> RepoLocation?
    private let idLock = NSLock()
    private var nextId = 0
    private var pending: Set<Int> = []
    private var owners: [Int: String] = [:]
    private var streams: [String: RepoStream] = [:]

    init(debounce: TimeInterval, latency: TimeInterval, resolve: @escaping @Sendable (String) -> RepoLocation?) {
        self.debounce = debounce
        self.latency = latency
        self.resolve = resolve
    }

    func counts() -> (streams: Int, subscribers: Int) {
        queue.sync { (streams.count, owners.count) }
    }

    func subscribe(root: String, onChange: @escaping @Sendable () -> Void) -> RepoWatchHandle {
        let id = idLock.withLock {
            nextId += 1
            return nextId
        }
        queue.async { self.pending.insert(id) }
        let resolve = self.resolve
        DispatchQueue.global(qos: .utility).async {
            let loc = resolve(root)
            self.queue.async { self.attach(id, loc, onChange) }
        }
        return RepoWatchHandle { self.queue.async { self.detach(id) } }
    }

    private func attach(_ id: Int, _ loc: RepoLocation?, _ onChange: @escaping @Sendable () -> Void) {
        guard pending.remove(id) != nil, let loc else { return }
        guard let stream = streams[loc.top] ?? open(loc) else { return }
        stream.subs[id] = RepoStream.Sub(debouncer: TickDebouncer(delay: debounce, queue: queue, fire: onChange), fire: onChange)
        owners[id] = loc.top
    }

    private func detach(_ id: Int) {
        pending.remove(id)
        guard let top = owners.removeValue(forKey: id), let stream = streams[top] else { return }
        stream.subs.removeValue(forKey: id)?.debouncer.cancel()
        if stream.subs.isEmpty { close(top) }
    }

    func rootChanged(_ top: String) {
        guard let stream = streams[top] else { return }
        let fires = stream.subs.values.map(\.fire)
        for id in stream.subs.keys { owners[id] = nil }
        close(top)
        for f in fires { f() }
    }

    private func close(_ top: String) {
        guard let stream = streams.removeValue(forKey: top) else { return }
        stream.stop()
        queue.async { withExtendedLifetime(stream) {} }
    }

    private func open(_ loc: RepoLocation) -> RepoStream? {
        let stream = RepoStream(location: loc, hub: self)
        guard stream.start(queue: queue, latency: latency) else { return nil }
        streams[loc.top] = stream
        return stream
    }
}

final class RepoStream: @unchecked Sendable {
    struct Sub {
        let debouncer: TickDebouncer
        let fire: @Sendable () -> Void
    }

    let location: RepoLocation
    weak var hub: RepoWatchHub?
    var subs: [Int: Sub] = [:]
    private var ref: FSEventStreamRef?
    private var alive = false

    init(location: RepoLocation, hub: RepoWatchHub) {
        self.location = location
        self.hub = hub
    }

    static let flags = UInt32(
        kFSEventStreamCreateFlagFileEvents | kFSEventStreamCreateFlagNoDefer | kFSEventStreamCreateFlagUseCFTypes | kFSEventStreamCreateFlagWatchRoot
    )

    func start(queue: DispatchQueue, latency: TimeInterval) -> Bool {
        var ctx = FSEventStreamContext(version: 0, info: Unmanaged.passUnretained(self).toOpaque(), retain: nil, release: nil, copyDescription: nil)
        let callback: FSEventStreamCallback = { _, info, count, paths, flags, _ in
            guard let info else { return }
            let stream = Unmanaged<RepoStream>.fromOpaque(info).takeUnretainedValue()
            stream.handle(count: count, paths: unsafeBitCast(paths, to: NSArray.self), flags: flags)
        }
        let paths = location.watchPaths as CFArray
        guard let s = FSEventStreamCreate(nil, callback, &ctx, paths, FSEventStreamEventId(kFSEventStreamEventIdSinceNow), latency, Self.flags) else { return false }
        FSEventStreamSetDispatchQueue(s, queue)
        guard FSEventStreamStart(s) else {
            FSEventStreamInvalidate(s)
            FSEventStreamRelease(s)
            return false
        }
        ref = s
        alive = true
        return true
    }

    func stop() {
        alive = false
        for sub in subs.values { sub.debouncer.cancel() }
        subs = [:]
        guard let s = ref else { return }
        ref = nil
        FSEventStreamStop(s)
        FSEventStreamInvalidate(s)
        FSEventStreamRelease(s)
    }

    func handle(count: Int, paths: NSArray, flags: UnsafePointer<FSEventStreamEventFlags>) {
        guard alive else { return }
        var hit = false
        for i in 0..<count {
            let f = flags[i]
            if f & UInt32(kFSEventStreamEventFlagRootChanged) != 0 {
                hub?.rootChanged(location.top)
                return
            }
            if hit { continue }
            if f & UInt32(kFSEventStreamEventFlagMustScanSubDirs) != 0 {
                hit = true
            } else if let p = paths[i] as? String, RepoWatchFilter.relevant(p, in: location) {
                hit = true
            }
        }
        if hit { for sub in subs.values { sub.debouncer.poke() } }
    }
}
