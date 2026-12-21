import SwiftUI
import OrreryBridge
import OrreryUI

struct UsageModelsCard: View {
    @Environment(ThemeStore.self) private var theme
    @Bindable var model: UsageModel
    let report: UsageReport

    var body: some View {
        let detail = report.detail ?? CoreUsageDetail()
        let top = detail.byModel.map(\.value).max() ?? 0
        Card(spacing: Space.sm) {
            SectionLabel(L.s("usage.models"))
            if detail.byModel.isEmpty {
                KitText(L.s("usage.emptyPeriod"), .small, tone: .tertiary)
            }
            ForEach(detail.byModel) { g in
                let on = model.model == g.id
                Button { model.model = on ? nil : g.id } label: {
                    HStack(spacing: Space.sm) {
                        Circle().fill(color(detail, g.id)).frame(width: Size.dot, height: Size.dot)
                        KitText(Format.shortModel(g.id) ?? g.id, .small).frame(width: Size.sizeBar, alignment: .leading)
                        SizeBar(fraction: top > 0 ? g.value / top : 0, tone: .secondary)
                        KitText(UsageText.value(g.value, metric: model.metric), .monoSmall, tone: .secondary).frame(width: Size.statColumn, alignment: .trailing)
                        if g.unpriced > 0 { ToneChip(L.s("usage.noPrice"), icon: .info, tone: .status(.waiting)) }
                        Spacer(minLength: 0)
                        if on { KitIcon(.check, size: .sm, tone: .accent) }
                    }
                    .frame(height: Size.row)
                    .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .accessibilityElement(children: .ignore)
                .accessibilityLabel(Format.shortModel(g.id) ?? g.id)
                .accessibilityValue(UsageA11y.modelValue(value: UsageText.value(g.value, metric: model.metric), unpriced: g.unpriced > 0))
                .accessibilityAddTraits(on ? .isSelected : [])
                .kitID("row", "usage-model-\(g.id)")
            }
        }
        .kitID("card", "usage-models")
    }

    private func color(_ d: CoreUsageDetail, _ id: String) -> Color {
        let slot = d.modelSlots[id] ?? 0
        return slot > 0 ? ChartModel.color(theme.palette, slot - 1).color : theme.palette.idle.color
    }
}
