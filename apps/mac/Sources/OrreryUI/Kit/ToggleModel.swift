import Foundation

public enum ToggleKind: Sendable, Equatable {
    case sw, checkbox, radio

    public var role: String {
        switch self {
        case .sw: "switch"
        case .checkbox: "checkbox"
        case .radio: "radio"
        }
    }
}

public enum CheckState: Sendable, Equatable {
    case off, on, mixed
}

public struct ToggleModel: Sendable, Equatable {
    public var kind: ToggleKind
    public var state: CheckState
    public var disabled: Bool

    public init(_ kind: ToggleKind, _ state: CheckState, disabled: Bool = false) {
        self.kind = kind
        self.state = state
        self.disabled = disabled
    }

    public var isOn: Bool { state == .on }

    @discardableResult
    public mutating func toggle() -> Bool {
        if disabled { return false }
        switch (kind, state) {
        case (.radio, .on): return false
        case (_, .on): state = .off
        default: state = .on
        }
        return true
    }
}

public enum SliderKey: Sendable, Equatable {
    case left, right, up, down, home, end
}

public struct SliderModel: Sendable, Equatable {
    public var min: Double
    public var max: Double
    public var step: Double
    public var value: Double
    public var disabled: Bool

    public init(min: Double, max: Double, step: Double, value: Double, disabled: Bool = false) {
        self.min = min
        self.max = Swift.max(max, min)
        self.step = Swift.max(step, Double.ulpOfOne)
        self.disabled = disabled
        self.value = min
        self.value = snap(value)
    }

    public func snap(_ v: Double) -> Double {
        let clamped = Swift.min(Swift.max(v, min), max)
        let steps = ((clamped - min) / step).rounded()
        return Swift.min(min + steps * step, max)
    }

    @discardableResult
    public mutating func set(_ v: Double) -> Bool {
        let next = snap(v)
        guard !disabled, abs(next - value) > Double.ulpOfOne else { return false }
        value = next
        return true
    }

    public var fraction: Double { max <= min ? 0 : (value - min) / (max - min) }

    @discardableResult
    public mutating func key(_ key: SliderKey, shift: Bool = false) -> Bool {
        let amount = shift ? step * 10 : step
        switch key {
        case .left, .down: return set(value - amount)
        case .right, .up: return set(value + amount)
        case .home: return set(min)
        case .end: return set(max)
        }
    }
}
