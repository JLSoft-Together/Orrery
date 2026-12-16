import SwiftUI

public enum UIZoom {
    public static let min = -3.0
    public static let max = 3.0
    public static let step = 0.5
    public static let prefKey = "ccm.zoom"

    public enum Action: Sendable, Equatable {
        case zoomIn, zoomOut, reset
    }

    public static func clamp(_ level: Double) -> Double {
        guard level.isFinite else { return 0 }
        let stepped = (level / step).rounded() * step
        return Swift.min(Swift.max(stepped, min), max)
    }

    public static func next(_ level: Double, _ action: Action) -> Double {
        switch action {
        case .reset: 0
        case .zoomIn: clamp(level + step)
        case .zoomOut: clamp(level - step)
        }
    }

    public static func factor(_ level: Double) -> Double { pow(1.2, level) }

    public static func percent(_ level: Double) -> Int { Int((100 * factor(level)).rounded()) }
}

private struct UIScaleKey: EnvironmentKey {
    static let defaultValue: CGFloat = 1
}

extension EnvironmentValues {
    public var uiScale: CGFloat {
        get { self[UIScaleKey.self] }
        set { self[UIScaleKey.self] = newValue }
    }
}
