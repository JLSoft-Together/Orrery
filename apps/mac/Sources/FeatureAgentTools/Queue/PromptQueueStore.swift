import Foundation
import Observation
import OrreryBridge

@MainActor
@Observable
public final class PromptQueueStore {
    public static let defaultsKey = "ccm.mac.queue.v1"
    public private(set) var queues: [String: PaneQueue] = [:]
    @ObservationIgnored private let defaults: UserDefaults

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        if let data = defaults.data(forKey: Self.defaultsKey), var map = try? JSONDecoder().decode([String: PaneQueue].self, from: data) {
            for k in map.keys { map[k]?.sanitize() }
            queues = map.filter { !$0.value.items.isEmpty || $0.value.paused }
        }
    }

    public func queue(_ key: String) -> PaneQueue { queues[key] ?? PaneQueue() }

    private func mutate(_ key: String, _ body: (inout PaneQueue) -> Void) {
        var q = queue(key)
        body(&q)
        queues[key] = q.items.isEmpty && !q.paused ? nil : q
        if let data = try? JSONEncoder().encode(queues) { defaults.set(data, forKey: Self.defaultsKey) }
    }

    @discardableResult
    public func add(_ key: String, text: String) -> Bool {
        var ok = false
        mutate(key) { ok = $0.add(text) }
        return ok
    }

    public func remove(_ key: String, id: String) { mutate(key) { $0.remove(id) } }

    public func move(_ key: String, id: String, by delta: Int) { mutate(key) { $0.move(id, by: delta) } }

    public func setPaused(_ key: String, _ paused: Bool) { mutate(key) { $0.paused = paused } }

    @discardableResult
    public func fillNow(_ key: String, fill: (String) -> Void) -> Bool {
        var taken: QueueItem?
        mutate(key) { taken = $0.takeNext() }
        guard let taken else { return false }
        fill(taken.text)
        return true
    }

    @discardableResult
    public func sessionChanged(_ key: String, previous: SessionStatus?, next: SessionStatus, fill: (String) -> Void) -> Bool {
        let q = queue(key)
        guard QueueAutoFill.shouldFill(previous: previous, next: next, paused: q.paused, hasItems: !q.items.isEmpty) else { return false }
        return fillNow(key, fill: fill)
    }

    public func prune(liveKeys: Set<String>) {
        queues = queues.filter { liveKeys.contains($0.key) }
        if let data = try? JSONEncoder().encode(queues) { defaults.set(data, forKey: Self.defaultsKey) }
    }
}
