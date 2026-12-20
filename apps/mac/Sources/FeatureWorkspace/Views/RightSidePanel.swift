import SwiftUI
import OrreryBridge
import OrreryUI

public struct RightSidePanel<Content: View>: View {
    @Environment(ThemeStore.self) private var theme
    let model: RightSideModel
    let width: CGFloat
    let content: (RightSideTab) -> Content

    public init(model: RightSideModel, width: CGFloat, @ViewBuilder content: @escaping (RightSideTab) -> Content) {
        self.model = model
        self.width = width
        self.content = content
    }

    public var body: some View {
        VStack(spacing: 0) {
            head
            content(model.tab)
                .id(model.tab)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .frame(width: width)
        .frame(maxHeight: .infinity)
        .kitSurface(.surface)
        .hairline(.leading)
        .overlay(alignment: .leading) {
            SplitDivider { model.resize(by: -$0) } onReset: { model.resetWidth() }
                .offset(x: -Size.seamHit / 2)
                .kitID("side-right", "handle")
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(L.s("side.title"))
        .kitID("side-right", "panel")
    }

    private var head: some View {
        let labels = RightSideFit.labels(width)
        return HStack(spacing: Dim.SideRight.tabGap) {
            ForEach(RightSideTab.allCases) { tab in
                RightSideTabButton(tab: tab, selected: tab == model.tab, label: labels || tab == model.tab) { model.select(tab) }
            }
            Spacer(minLength: 0)
            IconButton(.sidebarRight, label: "\(L.s("side.hide")) (\(CommandId.sideRight.shortcut?.display ?? ""))", id: "side-right-close") { model.setOpen(false) }
        }
        .padding(.horizontal, Dim.SideRight.tabPadX)
        .frame(height: Dim.SideRight.headHeight)
        .frame(maxWidth: .infinity)
        .background(theme.palette.canvas.color)
        .hairline(.bottom)
    }
}

struct RightSideTabButton: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.isFocused) private var focused
    @State private var hovering = false
    let tab: RightSideTab
    let selected: Bool
    let label: Bool
    let action: () -> Void

    var body: some View {
        let p = theme.palette
        let fill = selected ? p.selected : hovering ? p.hover : RGBA(0, alpha: 0)
        let title = L.s(tab.titleKey)
        Button(action: action) {
            HStack(spacing: Dim.SideRight.tabGap) {
                Image(systemName: tab.icon.rawValue)
                    .font(.system(size: Dim.SideRight.tabIcon))
                if label {
                    Text(title)
                        .font(.system(size: Dim.SideRight.tabText, weight: .medium))
                        .lineLimit(1)
                }
            }
            .foregroundStyle((selected ? p.ink : p.ink2).color)
            .padding(.horizontal, label ? Dim.SideRight.tabPadX : 0)
            .frame(minWidth: Dim.SideRight.tab, minHeight: Dim.SideRight.tab, maxHeight: Dim.SideRight.tab)
            .background(RoundedRectangle(cornerRadius: Dim.SideRight.tabRadius, style: .continuous).fill(fill.color))
            .overlay {
                if focused {
                    RoundedRectangle(cornerRadius: Dim.SideRight.tabRadius, style: .continuous)
                        .strokeBorder(p.accent.color, lineWidth: Dim.Button.ring / 2)
                }
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .kitFocusable()
        .onHover { hovering = $0 }
        .help(title)
        .accessibilityLabel(title)
        .accessibilityAddTraits(selected ? [.isButton, .isSelected] : .isButton)
        .kitID("side-right", "tab-\(tab.rawValue)")
    }
}
