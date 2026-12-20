import SwiftUI

public struct EmptyState<Action: View>: View {
    let icon: Icon
    let title: String
    let message: String
    let action: Action

    public init(_ icon: Icon, title: String, message: String, @ViewBuilder action: () -> Action = { EmptyView() }) {
        self.icon = icon
        self.title = title
        self.message = message
        self.action = action()
    }

    public var body: some View {
        VStack(spacing: Dim.Empty.gap) {
            EmptyRing(icon: icon)
            KitText(title, .bodyStrong)
            KitText(message, .small, tone: .secondary, lines: 3)
                .multilineTextAlignment(.center)
                .frame(maxWidth: Dim.Empty.noteMax)
            action
        }
        .padding(Space.x4)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .accessibilityElement(children: .combine)
        .kitID("empty", title)
    }
}

struct EmptyRing: View {
    @Environment(ThemeStore.self) private var theme
    let icon: Icon

    var body: some View {
        let p = theme.palette
        Image(systemName: icon.rawValue)
            .font(.system(size: Dim.Empty.icon, weight: .regular))
            .foregroundStyle(p.ink3.color)
            .frame(width: Dim.Empty.ring, height: Dim.Empty.ring)
            .background(Circle().fill(p.hover.color))
            .overlay(Circle().strokeBorder(p.line.color, lineWidth: Size.seam))
            .accessibilityHidden(true)
    }
}

public struct Shimmer: View {
    @Environment(ThemeStore.self) private var theme
    @State private var dim = false
    let width: CGFloat
    let height: CGFloat

    public init(width: CGFloat, height: CGFloat = Space.lg) {
        self.width = width
        self.height = height
    }

    public var body: some View {
        RoundedRectangle(cornerRadius: height / 2)
            .fill(theme.palette.ink.with(alpha: dim ? 0.05 : 0.1).color)
            .frame(width: width, height: height)
            .onAppear {
                guard theme.motion == .full else { return }
                withAnimation(.easeInOut(duration: 0.9).repeatForever(autoreverses: true)) { dim = true }
            }
            .accessibilityHidden(true)
    }
}

public struct ShimmerRows: View {
    let count: Int

    public init(count: Int = 6) {
        self.count = count
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: Space.xxl) {
            ForEach(0..<count, id: \.self) { i in
                Shimmer(width: [150, 120, 170, 110, 140, 90][i % 6])
                    .padding(.leading, Space.md + CGFloat(i % 3) * Space.treeIndent)
            }
        }
        .padding(.top, Space.lg)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        .accessibilityLabel(L.s("state.loading"))
    }
}
