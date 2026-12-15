import SwiftUI

public enum SplitMetrics {
    public static let defaultWidth: CGFloat = 220
    public static let minWidth: CGFloat = 160
    public static let maxFraction: CGFloat = 0.45

    public static func widthKey(_ id: String) -> String { "ccm.mac.split.v1.\(id).width" }
    public static func collapsedKey(_ id: String) -> String { "ccm.mac.split.v1.\(id).collapsed" }

    public static func clamp(_ width: CGFloat, total: CGFloat, min lo: CGFloat = minWidth, maxFraction: CGFloat = maxFraction) -> CGFloat {
        let hi = Swift.max(lo, total * maxFraction)
        return Swift.min(Swift.max(width, lo), hi)
    }
}

public struct ResizableSplit<Side: View, Detail: View>: View {
    @AppStorage private var width: Double
    @AppStorage private var collapsed: Bool
    @State private var live: CGFloat?
    let defaultWidth: CGFloat
    let side: Side
    let detail: Detail

    public init(id: String, defaultWidth: CGFloat = SplitMetrics.defaultWidth, @ViewBuilder side: () -> Side, @ViewBuilder detail: () -> Detail) {
        _width = AppStorage(wrappedValue: Double(defaultWidth), SplitMetrics.widthKey(id))
        _collapsed = AppStorage(wrappedValue: false, SplitMetrics.collapsedKey(id))
        self.defaultWidth = defaultWidth
        self.side = side()
        self.detail = detail()
    }

    public var body: some View {
        GeometryReader { geo in
            HStack(spacing: 0) {
                if !collapsed {
                    side
                        .frame(width: SplitMetrics.clamp(live ?? CGFloat(width), total: geo.size.width))
                        .frame(maxHeight: .infinity)
                    Hairline(vertical: true)
                        .overlay {
                            SplitDivider(onDrag: { d in
                                live = SplitMetrics.clamp((live ?? CGFloat(width)) + d, total: geo.size.width)
                            }, onReset: {
                                live = nil
                                width = Double(defaultWidth)
                            })
                        }
                        .zIndex(1)
                        .onChange(of: live) { _, v in
                            if let v { width = Double(v) }
                        }
                }
                detail.frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
    }
}

public struct SidebarToggle: View {
    @AppStorage private var collapsed: Bool
    let label: String
    let shortcut: Shortcut?

    public init(id: String, label: String, shortcut: Shortcut? = nil) {
        _collapsed = AppStorage(wrappedValue: false, SplitMetrics.collapsedKey(id))
        self.label = label
        self.shortcut = shortcut
    }

    public var body: some View {
        HStack(spacing: 0) {
            IconButton(collapsed ? .sidebarShow : .sidebarHide, label: label + (shortcut.map { " (\($0.display))" } ?? "")) { collapsed.toggle() }
            if let shortcut { KeyAction(shortcut) { collapsed.toggle() } }
        }
        .accessibilityValue(L.s(collapsed ? "split.collapsed" : "split.expanded"))
    }
}
