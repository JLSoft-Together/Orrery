import SwiftUI
import OrreryBridge
import OrreryUI

public struct AppRailView: View {
    @Environment(ThemeStore.self) private var theme
    let selected: String?
    let waiting: Int
    let orbitEnabled: Bool
    let select: (AppRailStop) -> Void

    public init(selected: String?, waiting: Int = 0, orbitEnabled: Bool = CommandId.orbitEnabled, select: @escaping (AppRailStop) -> Void) {
        self.selected = selected
        self.waiting = waiting
        self.orbitEnabled = orbitEnabled
        self.select = select
    }

    public var body: some View {
        VStack(spacing: 0) {
            group(AppRailStops.visiblePages(orbit: orbitEnabled))
            Spacer(minLength: Dim.AppRail.gap)
            group(AppRailStops.footer)
        }
        .padding(.top, Dim.AppRail.padTop)
        .padding(.bottom, Dim.AppRail.padBottom)
        .frame(width: Dim.AppRail.width)
        .frame(maxHeight: .infinity)
        .kitSurface(.chrome)
        .overlay(alignment: .trailing) {
            Rectangle()
                .fill(theme.palette.line.color)
                .frame(width: Dim.Frame.cardLine)
                .padding(.vertical, Dim.AppRail.lineInset)
                .accessibilityHidden(true)
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(L.s("appRail.label"))
        .kitID("app-rail", "column")
    }

    private func group(_ stops: [AppRailStop]) -> some View {
        VStack(spacing: Dim.AppRail.gap) {
            ForEach(stops) { stop in
                AppRailButton(
                    stop: stop, label: AppRailStops.label(stop, count: waiting), selected: stop.id == selected,
                    count: stop.id == AppRailStops.inbox.id ? waiting : 0
                ) { select(stop) }
            }
        }
    }
}

struct AppRailButton: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.isFocused) private var focused
    @State private var hovering = false
    let stop: AppRailStop
    let label: String
    let selected: Bool
    let count: Int
    let action: () -> Void

    var body: some View {
        let p = theme.palette
        let fill = selected ? p.ink.with(alpha: Dim.AppRail.active) : hovering ? p.ink.with(alpha: Dim.AppRail.hover) : RGBA.clear
        Button(action: action) {
            Image(systemName: stop.icon.rawValue)
                .kitFont(size: Dim.AppRail.icon)
                .foregroundStyle((selected ? p.ink : p.ink2).color)
                .opacity(selected || hovering ? 1 : Dim.AppRail.idle)
                .frame(width: Dim.AppRail.button, height: Dim.AppRail.button)
                .background(RoundedRectangle(cornerRadius: Dim.AppRail.buttonRadius, style: .continuous).fill(fill.color))
                .overlay {
                    if focused {
                        RoundedRectangle(cornerRadius: Dim.AppRail.buttonRadius, style: .continuous)
                            .strokeBorder(p.accent.color, lineWidth: Dim.Button.ring / 2)
                    }
                }
                .overlay(alignment: .topTrailing) {
                    if count > 0 { CountBadge(count).offset(x: Dim.AppRail.tipGap, y: -Dim.AppRail.tipGap) }
                }
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .kitFocusable()
        .onHover { hovering = $0 }
        .help(label)
        .accessibilityLabel(label)
        .accessibilityAddTraits(selected ? [.isButton, .isSelected] : .isButton)
        .kitID("app-rail", stop.testId)
    }
}
