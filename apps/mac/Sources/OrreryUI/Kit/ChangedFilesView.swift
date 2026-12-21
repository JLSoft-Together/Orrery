import SwiftUI
import OrreryBridge

public struct ChangedFilesView: View {
    @Environment(ThemeStore.self) private var theme
    @State private var expanded = false
    let model: ChangedFilesModel
    let viewChanges: () -> Void

    public init(_ model: ChangedFilesModel, expanded: Bool = false, viewChanges: @escaping () -> Void = {}) {
        self.model = model
        self.viewChanges = viewChanges
        _expanded = State(initialValue: expanded)
    }

    public var body: some View {
        Panel(surface: .raised, elevation: .hairline, radius: Radius.card, padding: 0) {
            VStack(alignment: .leading, spacing: 0) {
                header
                VStack(spacing: 0) {
                    ForEach(model.visible(expanded: expanded)) { ChangedFileRow(file: $0, approx: model.approx) }
                }
                .padding(.horizontal, Space.sm)
                .padding(.bottom, Space.xs)
                actions
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(L.f("files.title", model.count))
        .kitID("changedfiles", model.id)
    }

    private var approxMark: String { model.approx ? "~" : "" }

    private var header: some View {
        HStack(spacing: Space.md) {
            KitIcon(.diff, size: .sm, tone: .secondary)
            KitText(L.f("files.title", model.count), .smallStrong)
            Spacer(minLength: Space.md)
            Text(verbatim: "\(approxMark)+\(model.added)")
                .foregroundStyle(theme.tokens.diffAddColor)
            Text(verbatim: "\u{2212}\(model.removed)")
                .foregroundStyle(theme.tokens.diffDelColor)
        }
        .font(TypeStyle.monoSmall.font)
        .monospacedDigit()
        .padding(.horizontal, Space.xl)
        .padding(.vertical, Space.lg)
        .kitID("changedfiles", "total")
    }

    private var actions: some View {
        HStack(spacing: Space.md) {
            if model.hiddenCount > 0 {
                KitButton(expanded ? L.s("files.less") : L.f("files.more", model.hiddenCount), icon: expanded ? .chevronUp : .chevronDown, variant: .ghost, id: "changedfiles.toggle") {
                    expanded.toggle()
                }
            }
            Spacer(minLength: Space.md)
            KitButton(L.s("files.view"), icon: .diff, variant: .primary, id: "changedfiles.view", action: viewChanges)
        }
        .padding(.horizontal, Space.xl)
        .padding(.top, Space.sm)
        .padding(.bottom, Space.lg)
    }
}

struct ChangedFileRow: View {
    @Environment(ThemeStore.self) private var theme
    let file: ChangedFile
    let approx: Bool

    var body: some View {
        let t = theme.tokens
        HStack(spacing: Space.md) {
            KitIcon(.file, size: .sm, tone: .secondary)
            HStack(spacing: 0) {
                KitText(file.dir, .monoSmall, tone: .tertiary, truncation: .head)
                    .layoutPriority(-1)
                KitText(file.name, .monoSmall).fixedSize()
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            Text(file.status.rawValue)
                .font(TypeStyle.tinyStrong.font)
                .foregroundStyle(badgeInk(t))
                .frame(width: Dim.Plan.badge, height: Dim.Plan.badge)
                .background(badgeFill(t), in: RoundedRectangle(cornerRadius: Dim.Plan.badgeRadius, style: .continuous))
                .accessibilityLabel(L.s("files.status.\(file.status.rawValue)"))
            MiniBars(added: file.added, removed: file.removed)
            Text(count)
                .font(TypeStyle.tiny.font)
                .monospacedDigit()
                .foregroundStyle(Tone.secondary.rgba(theme.palette).color)
                .frame(minWidth: Dim.Plan.countWidth, alignment: .trailing)
        }
        .padding(.horizontal, Space.sm)
        .padding(.vertical, Space.sm)
        .accessibilityElement(children: .combine)
        .help(file.path)
        .kitID("changedfiles", "row.\(file.path)")
    }

    private var count: String {
        let mark = approx ? "~" : ""
        if file.status == .deleted { return "\(mark)\u{2212}\(file.removed)" }
        return file.removed > 0 ? "\(mark)+\(file.added) \u{2212}\(file.removed)" : "\(mark)+\(file.added)"
    }

    private func badgeInk(_ t: TokensDto) -> Color {
        switch file.status {
        case .added: t.diffAddColor
        case .modified: t.workingColor
        case .deleted: t.diffDelColor
        }
    }

    private func badgeFill(_ t: TokensDto) -> Color {
        switch file.status {
        case .added: t.diffAddSoftColor
        case .modified: t.workingSoftColor
        case .deleted: t.diffDelSoftColor
        }
    }
}

struct MiniBars: View {
    @Environment(ThemeStore.self) private var theme
    let added: Int
    let removed: Int

    var body: some View {
        let on = Self.greens(added: added, removed: removed)
        HStack(spacing: Space.xxs / 2) {
            ForEach(0..<Dim.Plan.miniBars, id: \.self) { i in
                RoundedRectangle(cornerRadius: Space.xxs / 2)
                    .fill(color(i, on: on))
                    .frame(width: Dim.Plan.miniBarW, height: Dim.Plan.miniBarH)
            }
        }
        .accessibilityHidden(true)
    }

    private func color(_ i: Int, on: Int) -> Color {
        if added + removed == 0 { return theme.tokens.fillStrongColor }
        return i < on ? theme.tokens.diffAddColor : theme.tokens.diffDelColor
    }

    static func greens(added: Int, removed: Int) -> Int {
        let total = added + removed
        guard total > 0 else { return 0 }
        var n = Int((Double(Dim.Plan.miniBars) * Double(added) / Double(total)).rounded())
        if added > 0, n == 0 { n = 1 }
        if removed > 0, n == Dim.Plan.miniBars { n = Dim.Plan.miniBars - 1 }
        return n
    }
}
