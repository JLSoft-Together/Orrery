import SwiftUI
import OrreryBridge
import OrreryUI

private typealias D = Dim.SettingsPage

struct SettingsTabBar: View {
    @Environment(ThemeStore.self) private var theme
    @FocusState private var focused: Bool
    let model: SettingsModel

    private var tabs: [SettingsTab] { model.page.tabs }

    private func nav(_ key: NavKey) -> KeyPress.Result {
        var m = SegmentedModel(count: tabs.count, selected: tabs.firstIndex { $0.id == model.tab } ?? 0, role: .tablist)
        if m.key(key) { model.setTab(tabs[m.selected].id) }
        return .handled
    }

    var body: some View {
        FlowRow(spacing: D.tabGap) {
            ForEach(tabs) { tab($0) }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .hairline(.bottom)
        .focusable()
        .focused($focused)
        .focusEffectDisabled()
        .dialogRegister($focused)
        .onKeyPress(.leftArrow) { nav(.left) }
        .onKeyPress(.rightArrow) { nav(.right) }
        .onKeyPress(.home) { nav(.home) }
        .onKeyPress(.end) { nav(.end) }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(L.s(model.page.titleKey))
        .accessibilityAddTraits(.isTabBar)
        .kitID("tabs", "settings")
    }

    private func tab(_ t: SettingsTab) -> some View {
        let on = model.tab == t.id
        let count = model.tabCount(t.id)
        return Button { model.setTab(t.id) } label: {
            HStack(spacing: Space.sm) {
                KitText(L.s(t.titleKey), on ? .bodyStrong : .body, tone: on ? .primary : .secondary)
                if let count { KitText(String(count), .small, tone: .tertiary).monospacedDigit() }
            }
            .padding(.horizontal, Space.xs)
            .frame(height: D.tabHeight)
            .overlay(alignment: .bottom) {
                Rectangle()
                    .fill(on ? theme.palette.accent.color : .clear)
                    .frame(height: D.tabLine)
            }
            .overlay {
                if on && focused {
                    KitShape.inner.stroke(theme.palette.accent.color, lineWidth: Size.focusRing)
                }
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .accessibilityLabel([L.s(t.titleKey), count.map(String.init)].compactMap { $0 }.joined(separator: ", "))
        .accessibilityAddTraits(on ? [.isButton, .isSelected] : .isButton)
        .kitID("tab", "settings-\(t.id)")
    }
}
