import SwiftUI

public enum Density: String, CaseIterable, Sendable {
    case compact, regular, comfy

    public static let key = "ccm.density"

    public init(stored: String?) {
        self = stored.flatMap(Density.init(rawValue:)) ?? .regular
    }

    public var rowFactor: CGFloat {
        switch self {
        case .compact: 40.0 / 48.0
        case .regular: 1
        case .comfy: 56.0 / 48.0
        }
    }

    public var paneHead: CGFloat {
        switch self {
        case .compact: 30
        case .regular: Size.paneHead
        case .comfy: 38
        }
    }

    public var settingsPadY: CGFloat {
        switch self {
        case .compact: 6
        case .regular: Dim.SettingsPage.rowPadY
        case .comfy: 12
        }
    }

    public var settingsRowMin: CGFloat {
        Dim.SettingsPage.rowMin - Dim.SettingsPage.rowPadY + settingsPadY
    }

    public func row(_ base: CGFloat) -> CGFloat {
        (base * rowFactor).rounded()
    }
}

private struct DensityKey: EnvironmentKey {
    static let defaultValue = Density.regular
}

extension EnvironmentValues {
    public var density: Density {
        get { self[DensityKey.self] }
        set { self[DensityKey.self] = newValue }
    }
}

extension View {
    public func paneHeadHeight() -> some View { modifier(PaneHeadHeight()) }
}

private struct PaneHeadHeight: ViewModifier {
    @Environment(\.density) private var density

    func body(content: Content) -> some View {
        content.frame(height: density.paneHead)
    }
}
