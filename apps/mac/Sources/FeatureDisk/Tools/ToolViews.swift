import SwiftUI
import OrreryBridge
import OrreryUI

struct ToolRow<Actions: View>: View {
    let title: String
    let subtitle: String?
    let meta: String?
    let help: String
    let checked: Bool?
    let enabled: Bool
    let status: (SessionStatus, String)?
    let toggle: () -> Void
    let actions: Actions

    init(
        _ title: String, subtitle: String? = nil, meta: String? = nil, help: String? = nil, checked: Bool? = nil, enabled: Bool = true,
        status: (SessionStatus, String)? = nil, toggle: @escaping () -> Void = {}, @ViewBuilder actions: () -> Actions = { EmptyView() }
    ) {
        self.title = title
        self.subtitle = subtitle
        self.meta = meta
        self.help = help ?? title
        self.checked = checked
        self.enabled = enabled
        self.status = status
        self.toggle = toggle
        self.actions = actions()
    }

    var body: some View {
        HStack(spacing: Space.sm) {
            if let checked {
                Button(action: toggle) {
                    KitIcon(checked ? .checkOn : .checkOff, size: .lg, tone: checked ? .accent : .tertiary)
                }
                .buttonStyle(.plain)
                .disabled(!enabled)
                .opacity(enabled ? 1 : 0.35)
                .accessibilityLabel(title)
                .accessibilityAddTraits(checked ? .isSelected : [])
            }
            VStack(alignment: .leading, spacing: Space.xxs) {
                KitText(title, .small, truncation: .middle)
                if let subtitle { KitText(subtitle, .caption, tone: .tertiary, lines: 2, truncation: .middle) }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .help(help)
            if let status {
                HStack(spacing: Space.xxs) {
                    KitIcon(status.0 == .error ? .error : status.0 == .done ? .done : status.0 == .working ? .working : .waiting, size: .sm, tone: .status(status.0))
                    KitText(status.1, .caption, tone: .status(status.0))
                }
                .accessibilityElement(children: .combine)
            }
            if let meta { KitText(meta, .monoSmall, tone: .secondary).fixedSize() }
            actions
        }
        .padding(.horizontal, Space.md)
        .padding(.vertical, Space.xs)
        .frame(minHeight: Size.row)
        .kitSurface(checked == true ? .selected : .clear)
        .accessibilityElement(children: .contain)
    }
}

struct ToolNoticeView: View {
    let notice: ToolNotice?

    var body: some View {
        switch notice {
        case .info(let t): InlineNote(t, icon: .info)
        case .warning(let t): InlineNote(t, tone: .status(.waiting), icon: .waiting)
        case .error(let t): InlineNote(t, tone: .status(.error), icon: .error)
        case nil: EmptyView()
        }
    }
}

struct ToolFailure: View {
    let error: ChannelError
    var retry: (() -> Void)?

    var body: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            ToolNoticeView(notice: .channel(error))
            if let retry { KitButton(L.s("m6.retry"), icon: .refresh, action: retry) }
        }
    }
}

struct OutcomeView: View {
    let outcome: DiskOutcome

    var body: some View {
        if let r = outcome.result {
            VStack(alignment: .leading, spacing: Space.xs) {
                InlineNote(
                    L.f(r.permanent ? "disk.deletedPerm" : "disk.deletedTrash", r.done.count, DiskFormat.size(r.freed), r.failed.count),
                    tone: r.failed.isEmpty ? .secondary : .status(.waiting), icon: r.failed.isEmpty ? .done : .waiting,
                    close: { outcome.clear() }
                )
                FailureList(items: r.failed)
            }
        }
    }
}

struct FailureList: View {
    static let limit = 50
    let items: [FailedItem]

    var body: some View {
        ForEach(Array(items.prefix(Self.limit).enumerated()), id: \.offset) { _, f in
            ToolRow(f.path.isEmpty ? L.s("m6.wholeRequest") : f.path, status: (.error, DiskReason.text(f.reason)))
        }
        if items.count > Self.limit { KitText(L.f("m6.more", items.count - Self.limit), .caption, tone: .tertiary) }
    }
}

struct DeleteBar: View {
    let count: Int
    let bytes: Double
    var permanent = true
    var disabled = false
    let delete: (Bool) -> Void

    var body: some View {
        HStack(spacing: Space.md) {
            KitText(L.f("m6.selected", count, DiskFormat.size(bytes)), .small, tone: .secondary)
            Spacer(minLength: 0)
            if permanent {
                KitButton(L.s("disk.delete"), variant: .danger, disabled: disabled || count == 0) { delete(true) }
            }
            KitButton(L.s("disk.trash"), icon: .trash, variant: .primary, disabled: disabled || count == 0) { delete(false) }
        }
    }
}
