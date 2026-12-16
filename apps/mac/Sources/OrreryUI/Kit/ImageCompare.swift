import SwiftUI
import AppKit

public enum ImageCompareMode: Sendable, Equatable, CaseIterable {
    case slider, onion, diff

    var labelKey: String {
        switch self {
        case .slider: "imagecompare.slider"
        case .onion: "imagecompare.onion"
        case .diff: "imagecompare.diff"
        }
    }
}

public struct ImageCompareModel: Sendable, Equatable {
    public var fraction: Double

    public init(fraction: Double = 0.5) {
        self.fraction = Self.clamp(fraction)
    }

    public static func clamp(_ f: Double) -> Double { min(max(f, 0), 1) }

    public mutating func nudge(_ delta: Double) { fraction = Self.clamp(fraction + delta) }
    public mutating func set(x: Double, width: Double) { if width > 0 { fraction = Self.clamp(x / width) } }
    public var percent: Int { Int((fraction * 100).rounded()) }
}

public struct ImageCompare: View {
    @Environment(ThemeStore.self) private var theme
    @State private var mode: ImageCompareMode = .slider
    @State private var model = ImageCompareModel()
    let before: NSImage
    let after: NSImage
    let id: String

    public init(before: NSImage, after: NSImage, id: String) {
        self.before = before
        self.after = after
        self.id = id
    }

    public var body: some View {
        VStack(spacing: Space.md) {
            Segmented(ImageCompareMode.allCases.map { ($0, L.s($0.labelKey)) }, selection: $mode, label: L.s("imagecompare.mode"), id: "\(id).mode")
            GeometryReader { geo in
                let w = geo.size.width
                ZStack(alignment: .leading) {
                    Image(nsImage: before).resizable().scaledToFit().frame(width: w, height: geo.size.height)
                    switch mode {
                    case .slider:
                        Image(nsImage: after).resizable().scaledToFit().frame(width: w, height: geo.size.height)
                            .mask(alignment: .leading) { Rectangle().frame(width: w * model.fraction) }
                        Rectangle().fill(theme.palette.accent.color).frame(width: Size.focusRing).offset(x: w * model.fraction - Size.focusRing / 2)
                    case .onion:
                        Image(nsImage: after).resizable().scaledToFit().frame(width: w, height: geo.size.height).opacity(model.fraction)
                    case .diff:
                        Image(nsImage: after).resizable().scaledToFit().frame(width: w, height: geo.size.height).blendMode(.difference)
                    }
                }
                .frame(width: w, height: geo.size.height)
                .clipped()
                .contentShape(Rectangle())
                .gesture(DragGesture(minimumDistance: 0).onChanged { if mode != .diff { model.set(x: $0.location.x, width: w) } })
            }
            .accessibilityElement()
            .accessibilityLabel(L.s("imagecompare.label"))
            .accessibilityValue(mode == .diff ? L.s("imagecompare.diff") : "\(model.percent)%")
            .accessibilityAdjustableAction { dir in model.nudge(dir == .increment ? 0.05 : -0.05) }
            .kitID("imagecompare", id)
        }
    }
}
