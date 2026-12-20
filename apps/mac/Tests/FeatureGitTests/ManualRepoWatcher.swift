import Foundation
import OrreryBridge

final class ManualRepoWatcher: RepoWatching, @unchecked Sendable {
    private let lock = NSLock()
    private var sinks: [Int: (root: String, fire: @Sendable () -> Void)] = [:]
    private var next = 0
    private var starts: [String] = []

    init() {}

    var started: [String] { lock.withLock { starts } }
    var active: Int { lock.withLock { sinks.count } }

    func fire(root: String? = nil) {
        let targets = lock.withLock { sinks.values.filter { root == nil || $0.root == root }.map(\.fire) }
        for t in targets { t() }
    }

    func watch(root: String, onChange: @escaping @Sendable () -> Void) -> RepoWatchHandle? {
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
