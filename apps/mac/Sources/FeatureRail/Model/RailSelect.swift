import Foundation
import OrreryBridge

public struct RailSelect: Equatable, Sendable {
    public private(set) var refs: Set<SessionRef> = []
    public private(set) var anchor: SessionRef?
    public private(set) var cursor: SessionRef?

    public init() {}

    public var count: Int { refs.count }
    public var isEmpty: Bool { refs.isEmpty }

    public func contains(_ ref: SessionRef) -> Bool { refs.contains(ref) }

    public mutating func toggle(_ ref: SessionRef) {
        if refs.contains(ref) { refs.remove(ref) } else { refs.insert(ref) }
        anchor = ref
        cursor = ref
    }

    public enum Step: Sendable, Equatable { case by(Int), first, last }

    public mutating func move(_ step: Step, extend: Bool, in order: [SessionRef], from fallback: SessionRef?) {
        guard !order.isEmpty else { return }
        let base = cursor ?? anchor ?? fallback
        let at = base.flatMap { order.firstIndex(of: $0) }
        let target: Int
        switch step {
        case .first: target = 0
        case .last: target = order.count - 1
        case .by(let d): target = min(max((at ?? (d > 0 ? -1 : order.count)) + d, 0), order.count - 1)
        }
        let ref = order[target]
        if extend {
            let from = anchor ?? base ?? ref
            if anchor == nil { anchor = from }
            let a = order.firstIndex(of: from) ?? target
            refs = Set(order[min(a, target)...max(a, target)])
        } else {
            refs = [ref]
            anchor = ref
        }
        cursor = ref
    }

    public mutating func range(to ref: SessionRef, in order: [SessionRef]) {
        guard let from = anchor, let a = order.firstIndex(of: from), let b = order.firstIndex(of: ref) else {
            refs = [ref]
            anchor = ref
            cursor = ref
            return
        }
        refs = Set(order[min(a, b)...max(a, b)])
        cursor = ref
    }

    public mutating func clear() {
        refs = []
        anchor = nil
        cursor = nil
    }

    public mutating func prune(keeping valid: Set<SessionRef>) {
        refs = refs.intersection(valid)
        if let anchor, !valid.contains(anchor) { self.anchor = nil }
        if let cursor, !valid.contains(cursor) { self.cursor = nil }
    }

    public func ordered(in order: [SessionRef]) -> [SessionRef] {
        order.filter { refs.contains($0) }
    }
}

public enum RailPinDrop {
    public static let prefix = "ws.session:"

    public static func payload(_ ref: SessionRef) -> String { prefix + SessionPins.key(ref) }

    public static func parse(_ text: String) -> SessionRef? {
        let key = text.hasPrefix(prefix) ? String(text.dropFirst(prefix.count)) : text
        guard let i = key.firstIndex(of: "|") else { return nil }
        let machine = String(key[..<i])
        let id = String(key[key.index(after: i)...])
        guard !machine.isEmpty, !id.isEmpty else { return nil }
        return SessionRef(machine: machine, id: id)
    }

    public enum Verdict: Sendable, Equatable { case pin, merge, reject }

    public static func verdict(source: SessionRef, target: SessionRef, rows: [RailRow], sameProject: Bool) -> Verdict {
        guard source != target else { return .reject }
        if accepts(source: source, target: target, rows: rows) { return .pin }
        return sameProject ? .merge : .reject
    }

    public static func accepts(source: SessionRef, target: SessionRef, rows: [RailRow]) -> Bool {
        guard source != target,
              let s = rows.first(where: { $0.isSession && $0.session == source }),
              let t = rows.first(where: { $0.isSession && $0.session == target }) else { return false }
        return s.marked && t.marked && s.parent != nil && s.parent == t.parent
    }
}
