import Foundation
import Observation
import Darwin

@MainActor
@Observable
public final class SessionPins {
    public static let prefKey = "ccm.mac.pins.v1"
    public static let cap = 200

    public private(set) var keys: Set<String>
    @ObservationIgnored private let defaults: UserDefaults

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        keys = Set(defaults.stringArray(forKey: Self.prefKey) ?? [])
    }

    public nonisolated static func key(_ ref: SessionRef) -> String { "\(ref.machine)|\(ref.id)" }

    public func isPinned(_ ref: SessionRef) -> Bool { keys.contains(Self.key(ref)) }

    public func toggle(_ ref: SessionRef) {
        let k = Self.key(ref)
        if keys.contains(k) { keys.remove(k) } else if keys.count < Self.cap { keys.insert(k) }
        defaults.set(keys.sorted(), forKey: Self.prefKey)
    }

    public func prune(alive: Set<String>) {
        let next = keys.intersection(alive)
        guard next != keys else { return }
        keys = next
        defaults.set(keys.sorted(), forKey: Self.prefKey)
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
