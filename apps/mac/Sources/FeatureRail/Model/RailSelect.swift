import Foundation
import OrreryBridge

public struct RailSelect: Equatable, Sendable {
    public private(set) var refs: Set<SessionRef> = []
    public private(set) var anchor: SessionRef?

    public init() {}

    public var count: Int { refs.count }
    public var isEmpty: Bool { refs.isEmpty }

    public func contains(_ ref: SessionRef) -> Bool { refs.contains(ref) }

    public mutating func toggle(_ ref: SessionRef) {
        if refs.contains(ref) { refs.remove(ref) } else { refs.insert(ref) }
        anchor = ref
    }

    public mutating func range(to ref: SessionRef, in order: [SessionRef]) {
        guard let from = anchor, let a = order.firstIndex(of: from), let b = order.firstIndex(of: ref) else {
            refs = [ref]
            anchor = ref
            return
        }
        refs = Set(order[min(a, b)...max(a, b)])
    }

    public mutating func clear() {
        refs = []
        anchor = nil
    }

    public mutating func prune(keeping valid: Set<SessionRef>) {
        refs = refs.intersection(valid)
        if let anchor, !valid.contains(anchor) { self.anchor = nil }
    }

    public func ordered(in order: [SessionRef]) -> [SessionRef] {
        order.filter { refs.contains($0) }
    }
}

public enum RailPinDrop {
    public static func parse(_ key: String) -> SessionRef? {
        guard let i = key.firstIndex(of: "|") else { return nil }
        let machine = String(key[..<i])
        let id = String(key[key.index(after: i)...])
        guard !machine.isEmpty, !id.isEmpty else { return nil }
        return SessionRef(machine: machine, id: id)
    }

    public static func accepts(source: SessionRef, target: SessionRef, rows: [RailRow]) -> Bool {
        guard source != target,
              let s = rows.first(where: { $0.isSession && $0.session == source }),
              let t = rows.first(where: { $0.isSession && $0.session == target }) else { return false }
        return s.marked && t.marked && s.parent != nil && s.parent == t.parent
    }
}
