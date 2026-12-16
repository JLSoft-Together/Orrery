import Foundation

public enum SegRole: Sendable, Equatable {
    case tablist, radiogroup
}

public enum NavKey: Sendable, Equatable {
    case left, right, home, end
}

public struct SegmentedModel: Sendable, Equatable {
    public var count: Int
    public var disabled: Set<Int>
    public var selected: Int
    public var role: SegRole

    public init(count: Int, selected: Int, disabled: Set<Int> = [], role: SegRole = .radiogroup) {
        self.count = count
        self.selected = selected
        self.disabled = disabled
        self.role = role
    }

    @discardableResult
    public mutating func select(_ at: Int) -> Bool {
        guard (0..<count).contains(at), !disabled.contains(at), at != selected else { return false }
        selected = at
        return true
    }

    @discardableResult
    public mutating func key(_ key: NavKey) -> Bool {
        switch key {
        case .home:
            guard let i = (0..<count).first(where: { !disabled.contains($0) }) else { return false }
            return select(i)
        case .end:
            guard let i = (0..<count).last(where: { !disabled.contains($0) }) else { return false }
            return select(i)
        case .left, .right:
            let step = key == .right ? 1 : -1
            var at = selected
            for _ in 0..<count {
                at = SelectModel.wrap(at, step, count)
                if !disabled.contains(at) { return select(at) }
            }
            return false
        }
    }
}
