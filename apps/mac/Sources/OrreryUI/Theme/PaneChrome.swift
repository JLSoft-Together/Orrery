import SwiftUI
import OrreryBridge

public struct PaneChrome: Sendable, Equatable {
    public var cardRadius: CGFloat
    public var borderWidth: CGFloat
    public var seamWidth: CGFloat
    public var headHeight: CGFloat
    public var tabHeight: CGFloat
    public var tabPadX: CGFloat
    public var tabGap: CGFloat
    public var tabRadius: CGFloat

    public init(_ dto: PaneDto) {
        cardRadius = CGFloat(dto.cardRadius)
        borderWidth = CGFloat(dto.borderW)
        seamWidth = CGFloat(dto.seamW)
        headHeight = CGFloat(dto.headH)
        tabHeight = CGFloat(dto.tabH)
        tabPadX = CGFloat(dto.tabPadX)
        tabGap = CGFloat(dto.tabGap)
        tabRadius = CGFloat(dto.tabRadius)
    }

    public static let frame = PaneChrome(ThemeBridge.pane(key: "orrery-dark"))

    public static func resolve(_ id: ThemeId) -> PaneChrome {
        PaneChrome(ThemeBridge.pane(key: id.rawValue))
    }

    public var card: RoundedRectangle { RoundedRectangle(cornerRadius: cardRadius, style: .continuous) }
    public var pill: RoundedRectangle { RoundedRectangle(cornerRadius: tabRadius, style: .continuous) }
}

public struct PaneColors: Sendable, Equatable {
    public var border: RGBA
    public var seam: RGBA
    public var tabHover: RGBA
    public var tabActive: RGBA
    public var tabActiveAccent: RGBA

    public init(_ chrome: ElevationChrome) {
        border = chrome.hairline
        seam = chrome.hairline
        tabHover = chrome.tintHover
        tabActive = chrome.tintSelected
        tabActiveAccent = chrome.tintAccent
    }
}

private struct PaneChromeKey: EnvironmentKey {
    static let defaultValue = PaneChrome.frame
}

extension EnvironmentValues {
    public var paneChrome: PaneChrome {
        get { self[PaneChromeKey.self] }
        set { self[PaneChromeKey.self] = newValue }
    }
}
