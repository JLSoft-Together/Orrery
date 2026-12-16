import SwiftUI
import OrreryBridge
import OrreryUI

struct QuotaCard: View {
    let data: QuotaCardData

    var body: some View {
        Card(spacing: Space.sm) {
            HStack(spacing: Space.sm) {
                KitIcon(Icon.provider(data.provider), size: .md, tone: data.provider.tone)
                KitText(L.s("launch.agent.\(data.provider.rawValue)"), .bodyStrong)
                if let plan = data.plan { Tag(plan) }
                if data.stale { ToneChip(L.s("usage.stale"), icon: .offline, tone: .status(.stale)).kitID("badge", "usage-stale-\(data.provider.rawValue)") }
                Spacer(minLength: 0)
                if let u = data.updated { KitText(L.f("usage.updated", u), .caption, tone: .tertiary) }
            }
            if data.windows.isEmpty {
                KitText(L.s("usage.quota.none"), .small, tone: .tertiary, lines: 2)
            } else {
                ForEach(data.windows) { QuotaWindowView(row: $0, stale: data.stale) }
            }
        }
        .frame(maxWidth: .infinity)
        .kitID("card", "usage-limits-\(data.provider.rawValue)")
    }
}

struct QuotaWindowView: View {
    let row: QuotaWindowRow
    let stale: Bool

    var body: some View {
        let live: Tone = switch row.level {
        case .ok: .status(.done)
        case .warn: .status(.waiting)
        case .critical: .status(.error)
        }
        let tone: Tone = stale ? .status(.stale) : live
        VStack(alignment: .leading, spacing: Space.xxs) {
            HStack(spacing: Space.sm) {
                KitText(L.s("usage.window.\(row.id)"), .small, tone: .secondary)
                Meter(fraction: stale ? 0 : row.usedPct / 100, tone: tone, width: Size.quotaMeter)
                KitIcon(stale ? .offline : row.level == .ok ? .done : .waiting, size: .sm, tone: tone)
                if stale {
                    KitText(L.s("usage.stale"), .smallStrong, tone: tone)
                } else {
                    KitText(String(Int(row.usedPct.rounded())) + "%", .smallStrong, tone: tone).monospacedDigit()
                    KitText(L.s("usage.level.\(String(describing: row.level))"), .caption, tone: tone)
                }
            }
            if !stale {
                HStack(spacing: Space.md) {
                    if let r = row.resetsIn { KitText(L.f("usage.resetsIn", r, Format.clock(row.resetsAt)), .caption, tone: .tertiary) }
                    if let f = row.fullIn {
                        KitText(L.f(row.fullBeforeReset ? "usage.fullBeforeReset" : "usage.fullIn", f), .caption, tone: row.fullBeforeReset ? .status(.error) : .tertiary)
                    }
                }
            }
        }
        .accessibilityElement(children: .combine)
        .kitID("gauge", "usage-\(row.id)")
    }
}
