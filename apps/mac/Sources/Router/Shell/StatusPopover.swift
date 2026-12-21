import SwiftUI
import OrreryBridge
import OrreryUI

struct StatusButton: View {
    let app: AppModel
    let icon: Icon
    let text: String
    let tone: Tone

    var body: some View {
        Button { app.shell.statusOpen.toggle() } label: {
            HStack(spacing: Space.xs) {
                KitIcon(icon, size: .sm, tone: tone)
                KitText(text, .small, tone: .secondary)
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .help(app.monitor.sourceLabel)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isButton)
        .kitID("chip", "status")
        .popover(isPresented: Binding(get: { app.shell.statusOpen }, set: { app.shell.statusOpen = $0 }), arrowEdge: .top) {
            StatusPopover(app: app, icon: icon, text: text, tone: tone)
        }
    }
}

struct StatusPopover: View {
    let app: AppModel
    let icon: Icon
    let text: String
    let tone: Tone

    var body: some View {
        let state = app.monitor.state
        PopoverCard(width: 300, id: "status") {
            VStack(alignment: .leading, spacing: Space.md) {
                HStack(spacing: Space.sm) {
                    KitIcon(icon, size: .md, tone: tone)
                    KitText(text, .bodyStrong)
                }
                KitText(app.monitor.sourceLabel, .small, tone: .tertiary, lines: 2)
                if app.monitor.isStale { InlineNote(L.s("status.stale.connection"), tone: .tertiary, icon: .offline) }
                Hairline()
                limits(L.s("status.claude"), .claude, state.limits)
                limits(L.s("status.codex"), .codex, state.codexLimits)
                if let at = [state.limits?.updatedAt, state.codexLimits?.updatedAt].compactMap({ $0.flatMap(Format.date) }).max() {
                    KitText(L.f("status.updatedAt", at.formatted(date: .omitted, time: .shortened)), .small, tone: .tertiary)
                }
            }
            .padding(Space.lg)
        }
    }

    private func limits(_ name: String, _ icon: Icon, _ l: PlanLimits?) -> some View {
        VStack(alignment: .leading, spacing: Space.xs) {
            HStack(spacing: Space.sm) {
                KitIcon(icon, size: .sm, tone: .secondary)
                KitText(name, .smallStrong, tone: .secondary)
            }
            if let five = l?.fiveHour { line(L.s("status.window.5h"), five) }
            if let seven = l?.sevenDay { line(L.s("status.window.7d"), seven) }
            if l?.fiveHour == nil, l?.sevenDay == nil { KitText(L.s("status.noData"), .small, tone: .tertiary) }
        }
    }

    private func line(_ label: String, _ w: LimitWindow) -> some View {
        let s = QuotaLevel.status(w.usedPct)
        return HStack(spacing: Space.sm) {
            KitText(label, .small, tone: .tertiary).frame(width: Size.quotaLabel, alignment: .leading)
            Meter(fraction: w.usedPct / 100, tone: .status(s), width: Size.quotaBar)
            KitIcon(Icon.status(s), size: .sm, tone: .status(s))
            KitText(String(Int(w.usedPct.rounded())) + "%", .small, tone: .status(s))
            let reset = Format.until(w.resetsAt)
            if !reset.isEmpty { KitText(reset, .small, tone: .tertiary) }
        }
    }
}
