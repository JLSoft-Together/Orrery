import Foundation
import Observation
import Darwin

@MainActor
@Observable
public final class SessionPins {
    public static let prefKey = "ccm.mac.pins.v2"
    public static let legacyKey = "ccm.mac.pins.v1"
    public static let cap = 200

    public private(set) var order: [String]
    public private(set) var keys: Set<String>
    @ObservationIgnored private let defaults: UserDefaults

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        let stored = defaults.stringArray(forKey: Self.prefKey) ?? (defaults.stringArray(forKey: Self.legacyKey) ?? []).sorted()
        var seen = Set<String>()
        order = stored.filter { seen.insert($0).inserted }
        keys = seen
    }

    public nonisolated static func key(_ ref: SessionRef) -> String { "\(ref.machine)|\(ref.id)" }

    public func isPinned(_ ref: SessionRef) -> Bool { keys.contains(Self.key(ref)) }

    public func toggle(_ ref: SessionRef) {
        set(ref, pinned: !isPinned(ref))
    }

    public func set(_ ref: SessionRef, pinned: Bool) {
        let k = Self.key(ref)
        if pinned, !keys.contains(k), order.count < Self.cap {
            order.append(k)
        } else if !pinned, keys.contains(k) {
            order.removeAll { $0 == k }
        } else {
            return
        }
        save()
    }

    public func move(_ ref: SessionRef, to target: SessionRef) {
        let k = Self.key(ref)
        let t = Self.key(target)
        guard let next = Self.moved(order, k, to: t) else { return }
        order = next
        save()
    }

    public nonisolated static func moved(_ order: [String], _ key: String, to target: String) -> [String]? {
        guard key != target, let from = order.firstIndex(of: key), let to = order.firstIndex(of: target) else { return nil }
        var next = order.filter { $0 != key }
        let at = (next.firstIndex(of: target) ?? next.count) + (from < to ? 1 : 0)
        next.insert(key, at: at)
        return next == order ? nil : next
    }

    public func prune(alive: Set<String>) {
        let next = order.filter { alive.contains($0) }
        guard next != order else { return }
        order = next
        save()
    }

    private func save() {
        keys = Set(order)
        defaults.set(order, forKey: Self.prefKey)
    }
}

public enum StopOutcome: Sendable, Equatable {
    case sent, notFound, refused
}

public protocol ProcessControl: Sendable {
    func terminate(pid: Int) -> StopOutcome
}

public struct SignalProcessControl: ProcessControl {
    public init() {}

    public func terminate(pid: Int) -> StopOutcome {
        guard ProcessGuard.allows(pid) else { return .refused }
        if Darwin.kill(pid_t(pid), SIGTERM) == 0 { return .sent }
        return errno == ESRCH ? .notFound : .refused
    }
}

public final class RecordingProcessControl: ProcessControl, @unchecked Sendable {
    private let lock = NSLock()
    private var log: [Int] = []

    public init() {}

    public var terminated: [Int] {
        lock.lock()
        defer { lock.unlock() }
        return log
    }

    public func terminate(pid: Int) -> StopOutcome {
        guard ProcessGuard.allows(pid) else { return .refused }
        lock.lock()
        log.append(pid)
        lock.unlock()
        return .sent
    }
}

public enum ProcessGuard {
    public static func allows(_ pid: Int) -> Bool {
        pid > 1 && pid != Int(getpid()) && pid != Int(getppid()) && pid <= Int(Int32.max)
    }
}

public struct AliasEdit: Sendable, Equatable {
    public static let maxLength = 120

    public var ref: SessionRef?
    public var draft = ""

    public init() {}

    public mutating func begin(_ ref: SessionRef, current: String) {
        self.ref = ref
        draft = current
    }

    public mutating func cancel() {
        ref = nil
    }

    public mutating func finish(_ session: TerminalSession?) -> (SessionRef, String?)? {
        guard let ref else { return nil }
        self.ref = nil
        guard let session, let change = Self.alias(draft, for: session) else { return nil }
        return (ref, change)
    }

    public static func alias(_ draft: String, for session: TerminalSession) -> String?? {
        let text = String(draft.trimmingCharacters(in: .whitespacesAndNewlines).prefix(maxLength))
        let next: String? = text.isEmpty || text == session.title ? nil : text
        return next == session.alias ? .none : .some(next)
    }
}
