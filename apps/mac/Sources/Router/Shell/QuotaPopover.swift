import SwiftUI
import OrreryBridge
import OrreryUI

enum QuotaLevel {
    static func status(_ pct: Double) -> SessionStatus {
        if pct >= 90 { return .error }
        if pct >= 70 { return .waiting }
        return .done
    }

    static func stale(_ limits: PlanLimits?, now: Date) -> Bool {
        guard let at = limits?.updatedAt.flatMap(Format.date) else { return false }
        return now.timeIntervalSince(at) > 30 * 60
    }
}

struct QuotaChip: View {
    let app: AppModel
    let id: String
    let name: String
    let icon: Icon
    let limits: PlanLimits?

    private var todayCost: Double? {
        guard let u = app.core.usage, u.todayCost > 0 || u.todayUnpriced else { return nil }
        return u.todayCost
    }

    private var todayUnpriced: Bool { app.core.usage?.todayUnpriced ?? false }

    var body: some View {
        let now = app.clock.now
        let stale = QuotaLevel.stale(limits, now: now)
        Button { app.shell.quotaOpen = app.shell.quotaOpen == id ? nil : id } label: {
            HStack(spacing: Space.sm) {
                KitIcon(icon, size: .sm, tone: .secondary)
                KitText(name, .caption, tone: .secondary)
                if let five = limits?.fiveHour {
                    Meter(fraction: five.usedPct / 100, tone: .status(QuotaLevel.status(five.usedPct)), width: Dim.StatusBar.quotaMeterWidth)
                    KitText(String(Int(five.usedPct.rounded())) + "%", .caption, tone: .secondary)
                    if let seven = limits?.sevenDay {
                        Meter(fraction: seven.usedPct / 100, tone: .status(QuotaLevel.status(seven.usedPct)), width: Dim.StatusBar.quotaMeterWidth)
                    }
                    if let full = QuotaForecast.fullAt(five, now: now) {
                        KitIcon(.quota, size: .sm, tone: .status(.waiting))
                            .help(L.f("status.fullAt", full.formatted(date: .omitted, time: .shortened)))
                    }
                } else {
                    KitText(L.s("status.noData"), .caption, tone: .tertiary)
                }
                if stale { KitText(L.s("status.stale"), .caption, tone: .tertiary) }
            }
            .opacity(stale ? 0.6 : 1)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isButton)
        .kitID("chip", "quota.\(id)")
        .popover(isPresented: Binding(get: { app.shell.quotaOpen == id }, set: { if !$0 { app.shell.quotaOpen = nil } }), arrowEdge: .top) {
            QuotaPopover(name: name, limits: limits, stale: stale, now: now, todayCost: todayCost, todayUnpriced: todayUnpriced) {
                app.shell.quotaOpen = nil
                app.perform(.usage)
            }
        }
    }
}

struct QuotaPopover: View {
    let name: String
    let limits: PlanLimits?
    let stale: Bool
    let now: Date
    let todayCost: Double?
    let todayUnpriced: Bool
    let openUsage: () -> Void

    var body: some View {
        PopoverCard(width: 300, id: "quota") {
            VStack(alignment: .leading, spacing: Space.md) {
                KitText(name, .bodyStrong)
                if stale { InlineNote(L.s("status.stale.note"), tone: .tertiary, icon: .waiting) }
                window(L.s("status.window.5h"), limits?.fiveHour, hours: QuotaForecast.windowHours)
                window(L.s("status.window.7d"), limits?.sevenDay, hours: 7 * 24)
                if let todayCost {
                    HStack(spacing: Space.sm) {
                        KitIcon(todayUnpriced ? .info : .usage, size: .sm, tone: todayUnpriced ? .status(.waiting) : .secondary)
                        KitText(todayCost > 0 ? L.f(todayUnpriced ? "status.costToday.min" : "status.costToday", MonitorAttention.usd(todayCost)) : L.s("usage.noPrice"), .small, tone: .secondary)
                    }
                }
                HStack {
                    Spacer()
                    KitButton(L.s("status.openUsage"), icon: .usage, action: openUsage)
                }
            }
            .padding(Space.lg)
        }
    }

    @ViewBuilder private func window(_ label: String, _ w: LimitWindow?, hours: Double) -> some View {
        VStack(alignment: .leading, spacing: Space.xs) {
            HStack(spacing: Space.sm) {
                KitText(label, .smallStrong, tone: .secondary)
                Spacer(minLength: Space.sm)
                if let w {
                    let s = QuotaLevel.status(w.usedPct)
                    KitIcon(Icon.status(s), size: .sm, tone: .status(s))
                    KitText(String(Int(w.usedPct.rounded())) + "%", .smallStrong, tone: .status(s))
                } else {
                    KitText(L.s("status.noData"), .small, tone: .tertiary)
                }
            }
            if let w {
                Meter(fraction: w.usedPct / 100, tone: .status(QuotaLevel.status(w.usedPct)), width: 268)
                HStack(spacing: Space.sm) {
                    let reset = Format.until(w.resetsAt, now: now)
                    if !reset.isEmpty { KitText(L.f("status.resetsIn", reset), .small, tone: .tertiary) }
                    if let at = w.resetsAt.flatMap(Format.date) {
                        KitText(at.formatted(date: .omitted, time: .shortened), .small, tone: .tertiary)
                    }
                }
                if let full = QuotaForecast.fullAt(w, now: now, hours: hours) {
                    Chip(L.f("status.fullAt", full.formatted(date: .omitted, time: .shortened)), icon: .quota, tone: .status(.waiting))
                }
            }
        }
    }
}
