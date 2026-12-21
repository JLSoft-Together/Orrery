import SwiftUI
import OrreryBridge
import OrreryUI

public struct FreqCommandsBar: View {
    @State private var model: FreqCommandsModel
    let fill: (String) -> Void

    public init(model: FreqCommandsModel, fill: @escaping (String) -> Void) {
        _model = State(initialValue: model)
        self.fill = fill
    }

    public var body: some View {
        Group {
            if model.stripVisible { strip }
        }
        .task { await model.load() }
    }

    private var strip: some View {
        HStack(spacing: Space.sm) {
            KitText(L.s("freqCmd.title"), .small, tone: .tertiary)
            ForEach(model.chips) { c in
                FreqChipButton(chip: c, model: model, fill: fill)
            }
            if model.chips.isEmpty && model.hiddenCount > 0 {
                Button { model.showHidden() } label: {
                    HStack(spacing: Space.xs) {
                        KitIcon(.read, size: .sm, tone: .secondary)
                        KitText(L.f("freqCmd.restore", model.hiddenCount), .small, tone: .secondary)
                    }
                }
                .buttonStyle(.plain)
                .kitID("button", "freq-restore")
            }
            Spacer(minLength: 0)
        }
        .padding(.horizontal, Space.md)
        .padding(.vertical, Space.sm)
        .frame(maxWidth: .infinity, alignment: .leading)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(L.s("freqCmd.label"))
        .kitSurface(.well)
    }
}

struct FreqChipButton: View {
    @Environment(ThemeStore.self) private var theme
    let chip: FreqChip
    let model: FreqCommandsModel
    let fill: (String) -> Void

    var body: some View {
        let p = theme.palette
        Button { fill(chip.cmd) } label: {
            HStack(spacing: Space.xs) {
                if chip.pinned { KitIcon(.pin, size: .sm, tone: .accent) }
                KitText(chip.cmd, .monoSmall, tone: .secondary, truncation: .tail)
                if chip.count > 1 { KitText(L.f("freqCmd.count", chip.count), .monoSmall, tone: .tertiary).fixedSize() }
            }
            .padding(.horizontal, Space.md)
            .frame(height: Size.chip)
            .frame(maxWidth: Dim.Terminal.freqChipMax)
            .shapeChrome(Capsule(), fill: p.raised, stroke: p.line2)
        }
        .buttonStyle(.plain)
        .help(L.f("freqCmd.chipTitle", chip.cmd))
        .accessibilityLabel(L.f("freqCmd.chipLabel", chip.cmd, chip.count))
        .kitID("chip", "freq-\(chip.cmd)")
        .contextMenu {
            Button(chip.pinned ? L.s("freqCmd.unpin") : L.s("freqCmd.pin")) { model.togglePin(chip.cmd) }
            Button(L.s("freqCmd.hide")) { model.hide(chip.cmd) }
            if model.hiddenCount > 0 { Button(L.f("freqCmd.showHidden", model.hiddenCount)) { model.showHidden() } }
        }
    }
}
