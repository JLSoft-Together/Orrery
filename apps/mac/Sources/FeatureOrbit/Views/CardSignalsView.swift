import SwiftUI
import OrreryBridge
import OrreryUI

struct CardSignalsView: View {
    let detail: SessionDetail
    let actions: OrbitActions
    @State private var open = false

    var body: some View {
        let s = detail.signals
        if !s.isEmpty {
            ClockReader { now in
                VStack(alignment: .leading, spacing: Space.xs) {
                    if let q = s.quiet { line(.alarm, L.f("signal.quiet", Format.duration(q)), tone: .status(.waiting), help: L.s("signal.quiet.help")) }
                    if let c = s.cache { cache(c, now: now) }
                    if let since = s.compactingSince {
                        line(.compact, L.f(s.compactAuto ? "signal.compactingAuto" : "signal.compacting", Format.age(since, now: now)), tone: .secondary)
                    }
                    if s.deniedCount > 0 {
                        line(.shield, L.f("signal.denied", s.deniedCount), tone: .status(.waiting), help: L.f("signal.denied.help", s.deniedTools.joined(separator: ", ")))
                    }
                    if let l = s.loop {
                        line(.refresh, L.f("signal.loop", l.tool ?? L.s("signal.unknownTool"), l.failures), tone: .status(.error), help: L.f("signal.loop.help", l.failures, l.calls))
                    }
                    if !s.conflictNames.isEmpty {
                        line(.clash, L.f("signal.conflict", s.conflictNames.joined(separator: ", ")), tone: .status(.waiting), help: L.s("signal.conflict.help"))
                    }
                    if s.sensitiveTotal > 0 { sensitive(s) }
                }
            }
            .accessibilityElement(children: .contain)
        }
    }

    @ViewBuilder private func cache(_ c: CacheSignal, now: Date) -> some View {
        if now >= c.expiresAt {
            let text = c.extraCost.map { L.f("signal.cache.coldCost", MonitorAttention.usd($0)) } ?? L.s("signal.cache.cold")
            line(.info, text, tone: .status(.waiting), help: L.f("signal.cache.coldHelp", ContextMeter.compact(c.tokens)))
        } else {
            line(.info, L.f("signal.cache.warm", Format.duration(c.expiresAt.timeIntervalSince(now))), tone: .tertiary, help: L.f("signal.cache.warmHelp", ContextMeter.compact(c.tokens)))
        }
    }

    @ViewBuilder private func sensitive(_ s: CardSignals) -> some View {
        Button { open.toggle() } label: {
            HStack(spacing: Space.xs) {
                KitIcon(.shield, size: .sm, tone: .status(.waiting))
                KitText(L.f("signal.sensitive.badge", s.sensitiveTotal), .small, tone: .status(.waiting))
                KitIcon(open ? .chevronUp : .chevronDown, size: .sm, tone: .tertiary)
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .kitFocusable()
        .kitID("signal", "sensitive")
        .help(L.s("signal.sensitive.help"))
        .accessibilityLabel(L.f("signal.sensitive.badge", s.sensitiveTotal))
        .accessibilityValue(L.s(open ? "signal.expanded" : "signal.collapsed"))
        if open {
            VStack(alignment: .leading, spacing: Space.sm) {
                ForEach(s.sensitive) { hit in hitRow(hit) }
            }
            .padding(Space.sm)
            .kitSurface(.sunken)
        }
    }

    private func hitRow(_ hit: SensitiveHit) -> some View {
        VStack(alignment: .leading, spacing: Space.xxs) {
            HStack(spacing: Space.sm) {
                KitText(ruleText(hit.rule), .small, truncation: .middle)
                Spacer(minLength: Space.xs)
                KitText(Format.clock(hit.at), .monoSmall, tone: .tertiary)
            }
            let meta = [hit.tool, hit.path].compactMap { $0 }.joined(separator: ", ")
            if !meta.isEmpty { KitText(meta, .caption, tone: .tertiary, truncation: .middle) }
            HStack(spacing: Space.xs) {
                if detail.isLocal, hit.canOpen {
                    KitButton(L.s("signal.sensitive.open"), icon: .file, variant: .ghost, id: "signal-sensitive-open") { actions.openFile(detail.ref, hit) }
                }
                if detail.isLocal, hit.project != nil {
                    KitButton(L.s("signal.sensitive.ignore"), icon: .close, variant: .ghost, id: "signal-sensitive-ignore") { actions.ignoreSensitive(detail.ref, hit) }
                        .help(L.f("signal.sensitive.ignoreHelp", ruleText(hit.rule), hit.project.flatMap { Format.lastPathComponent($0) } ?? ""))
                }
            }
        }
        .accessibilityElement(children: .contain)
    }

    private func ruleText(_ rule: String) -> String {
        SensitiveRuleText.key(rule).map(L.s) ?? SensitiveRuleText.custom(rule)
    }

    private func line(_ icon: Icon, _ text: String, tone: Tone, help: String? = nil) -> some View {
        HStack(spacing: Space.xs) {
            KitIcon(icon, size: .sm, tone: tone)
            KitText(text, .small, tone: tone, truncation: .middle)
        }
        .help(help ?? "")
        .accessibilityElement(children: .combine)
    }
}
