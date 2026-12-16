import SwiftUI
import AppKit

public enum ZoomHudModel {
    public static let visibleMs: UInt64 = 1200

    public static func label(_ percent: Int) -> String { L.f("zoom.label", percent) }

    public static func isVisible(shownAt: UInt64?, now: UInt64) -> Bool {
        guard let shownAt else { return false }
        return now &- shownAt < visibleMs
    }
}

public struct ZoomHud: View {
    @State private var shown = false
    @State private var hide: Task<Void, Never>?
    let percent: Int
    let id: String

    public init(percent: Int, id: String = "zoom") {
        self.percent = percent
        self.id = id
    }

    public var body: some View {
        Group {
            if shown {
                HStack(spacing: Space.sm) {
                    KitIcon(.zoom, size: .md, tone: .secondary)
                    KitText("\(percent)%", .smallStrong).monospacedDigit()
                }
                .padding(.horizontal, Space.xl)
                .frame(height: Size.chip + Space.md)
                .elevation(.floating, surface: .raised, radius: Radius.control)
                .allowsHitTesting(false)
                .accessibilityElement(children: .ignore)
                .accessibilityLabel(ZoomHudModel.label(percent))
                .kitID("zoomhud", id)
            }
        }
        .onChange(of: percent) { _, next in
            shown = true
            NSAccessibility.post(element: NSApp as Any, notification: .announcementRequested, userInfo: [.announcement: ZoomHudModel.label(next), .priority: NSAccessibilityPriorityLevel.medium.rawValue])
            hide?.cancel()
            hide = Task {
                try? await Task.sleep(nanoseconds: ZoomHudModel.visibleMs * 1_000_000)
                if !Task.isCancelled { shown = false }
            }
        }
        .onDisappear { hide?.cancel() }
    }
}
