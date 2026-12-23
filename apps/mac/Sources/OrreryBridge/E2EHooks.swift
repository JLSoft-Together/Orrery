import Foundation
import Synchronization

public struct NoticeEntry: Sendable, Equatable {
    public let seq: UInt64
    public let kind: String
    public let title: String
    public let body: String
    public let id: String?
    public let reply: Bool
}

public final class NoticeLog: Sendable {
    public static let shared = NoticeLog()
    public static let capacity = 500

    private struct State {
        var next: UInt64 = 1
        var rows: [NoticeEntry] = []
    }

    private let state = Mutex(State())

    public init() {}

    public func record(kind: String, title: String, body: String, id: String? = nil, reply: Bool = false) {
        state.withLock { s in
            s.rows.append(NoticeEntry(seq: s.next, kind: kind, title: title, body: body, id: id, reply: reply))
            s.next += 1
            if s.rows.count > Self.capacity { s.rows.removeFirst(s.rows.count - Self.capacity) }
        }
    }

    public func since(_ seq: UInt64) -> [NoticeEntry] {
        state.withLock { $0.rows.filter { $0.seq > seq } }
    }
}

public final class DialogAnswers: Sendable {
    public static let shared = DialogAnswers()

    private let queue = Mutex<[String: [JSONValue]]>([:])

    public init() {}

    public func push(dialog: String, value: JSONValue) {
        queue.withLock { $0[dialog, default: []].append(value) }
    }

    public var pending: Int {
        queue.withLock { $0.values.reduce(0) { $0 + $1.count } }
    }

    public func take(_ names: [String]) -> JSONValue? {
        queue.withLock { q in
            for name in names where !(q[name]?.isEmpty ?? true) {
                return q[name]?.removeFirst()
            }
            return nil
        }
    }

    public static func confirmIndex(_ value: JSONValue, buttons: [String], cancel: UInt32) -> UInt32 {
        switch value {
        case .bool(let ok): return ok ? 0 : cancel
        case .number(let n): return n >= 0 && Int(n) < max(buttons.count, 1) ? UInt32(n) : cancel
        case .string(let s):
            if s == "ok" { return 0 }
            if s == "cancel" { return cancel }
            return buttons.firstIndex(of: s).map(UInt32.init) ?? cancel
        default: return cancel
        }
    }

    public static func pickPaths(_ value: JSONValue) -> [String]? {
        switch value {
        case .string(let s): return s == "cancel" ? nil : [s]
        case .array(let a):
            let paths = a.compactMap(\.string)
            return paths.isEmpty ? nil : paths
        default: return nil
        }
    }
}
