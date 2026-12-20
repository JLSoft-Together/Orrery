import SwiftUI
import AppKit

public enum TitleDoubleClick: Equatable, Sendable {
    case zoom, minimize, none

    public static let preferenceKey = "AppleActionOnDoubleClick"

    public static func action(_ preference: String?) -> TitleDoubleClick {
        switch preference?.lowercased() {
        case "minimize": .minimize
        case "none": .none
        default: .zoom
        }
    }

    public static let legacyKey = "AppleMiniaturizeOnDoubleClick"

    public static func resolve(action preference: String?, legacyMinimize: Bool?) -> TitleDoubleClick {
        if let preference { return action(preference) }
        return legacyMinimize == true ? .minimize : .zoom
    }

    public static func current(_ defaults: UserDefaults = .standard) -> TitleDoubleClick {
        resolve(action: defaults.string(forKey: preferenceKey), legacyMinimize: defaults.object(forKey: legacyKey) == nil ? nil : defaults.bool(forKey: legacyKey))
    }
}

public struct WindowDragArea: NSViewRepresentable {
    public init() {}

    public func makeNSView(context: Context) -> DragView { DragView() }

    public func updateNSView(_ view: DragView, context: Context) {}

    public final class DragView: NSView {
        public override var mouseDownCanMoveWindow: Bool { false }

        public override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

        public override func mouseDown(with event: NSEvent) {
            guard let window else { return }
            if event.clickCount == 2 {
                switch TitleDoubleClick.current() {
                case .zoom: window.performZoom(nil)
                case .minimize: window.performMiniaturize(nil)
                case .none: break
                }
                return
            }
            window.performDrag(with: event)
        }
    }
}
