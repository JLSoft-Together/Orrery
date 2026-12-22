import SwiftUI
import OrreryBridge
import OrreryUI

struct TelegramExtras: View {
    let model: SettingsModel

    var body: some View {
        if case .ready = model.channels.load("ccm:telegram-state") {
            let tele = model.telegram
            let st = tele.current
            if st.configured {
                if let q = st.quiet { quiet(tele, q) }
                if let s = st.summary { summary(tele, s) }
                if let b = st.brief { brief(tele, b) }
                if let list = st.templates { TelegramTemplates(tele: tele, list: list) }
            }
        }
    }

    @ViewBuilder private func quiet(_ tele: TelegramModel, _ q: TeleQuiet) -> some View {
        let idle = tele.desk.idle
        SettingsRow(L.s("m4b.tele.quiet"), detail: L.s("m4b.tele.quietHint")) {
            KitSwitch(L.s("m4b.tele.quiet"), id: "telegram-quiet", isOn: Binding(get: { q.enabled }, set: { v in
                var next = q
                next.enabled = v
                Task { await tele.setQuiet(next) }
            }))
            .disabled(!idle)
        }
        if q.enabled {
            TeleTimeRow(title: L.s("m4b.tele.quietFrom"), at: q.from, id: "telegram-quiet-from", disabled: !idle) { delta in
                var next = q
                next.from = TeleTime.shift(q.from, delta, avoiding: q.to)
                Task { await tele.setQuiet(next) }
            }
            TeleTimeRow(title: L.s("m4b.tele.quietTo"), at: q.to, id: "telegram-quiet-to", disabled: !idle) { delta in
                var next = q
                next.to = TeleTime.shift(q.to, delta, avoiding: q.from)
                Task { await tele.setQuiet(next) }
            }
        }
    }

    @ViewBuilder private func summary(_ tele: TelegramModel, _ s: TeleSummary) -> some View {
        let idle = tele.desk.idle
        SettingsRow(L.s("m4b.tele.summary"), detail: L.s("m4b.tele.summaryHint")) {
            KitSwitch(L.s("m4b.tele.summary"), id: "telegram-summary", isOn: Binding(get: { s.enabled }, set: { v in
                var next = s
                next.enabled = v
                Task { await tele.setSummary(next) }
            }))
            .disabled(!idle)
        }
        if s.enabled {
            TeleTimeRow(title: L.s("m4b.tele.summaryAt"), at: s.at, id: "telegram-summary-at", disabled: !idle) { delta in
                var next = s
                next.at = TeleTime.shift(s.at, delta)
                Task { await tele.setSummary(next) }
            }
        }
    }

    @ViewBuilder private func brief(_ tele: TelegramModel, _ b: TeleBrief) -> some View {
        let idle = tele.desk.idle
        SettingsRow(L.s("m4b.tele.morning"), detail: L.s("m4b.tele.morningHint")) {
            KitSwitch(L.s("m4b.tele.morning"), id: "telegram-morning", isOn: Binding(get: { b.morning }, set: { v in
                var next = b
                next.morning = v
                Task { await tele.setBrief(next) }
            }))
            .disabled(!idle)
        }
        SettingsRow(L.s("m4b.tele.every"), detail: L.s("m4b.tele.everyHint")) {
            Segmented(TeleBrief.choices.map { ($0, $0 == 0 ? L.s("m4b.tele.off") : L.f("m4b.share.ttl.hour", String($0))) }, selection: Binding(get: { b.hours }, set: { h in
                guard h != b.hours else { return }
                var next = b
                next.hours = h
                Task { await tele.setBrief(next) }
            }), label: L.s("m4b.tele.every"), id: "telegram-every")
            .disabled(!idle)
        }
    }
}

struct TeleTimeRow: View {
    let title: String
    let at: String
    let id: String
    let disabled: Bool
    let step: (Int) -> Void

    var body: some View {
        SettingsRow(title) {
            HStack(spacing: Space.sm) {
                IconButton(.chevronDown, label: "\(L.s("m4b.tele.earlier")), \(title)", id: "\(id)-down") { step(-TeleTime.step) }
                    .disabled(disabled)
                KitText(at, .mono, tone: .primary)
                IconButton(.chevronUp, label: "\(L.s("m4b.tele.later")), \(title)", id: "\(id)-up") { step(TeleTime.step) }
                    .disabled(disabled)
            }
        }
    }
}

struct TelegramTemplates: View {
    @Bindable var tele: TelegramModel
    let list: [TeleTemplate]

    var body: some View {
        let idle = tele.desk.idle
        SetupHead(L.s("m4b.tele.tpl.title"))
        SetupHint(L.s("m4b.tele.tpl.hint"))
        ForEach(list) { t in
            SettingsRow(t.label, detail: t.text.replacingOccurrences(of: "\n", with: " ")) {
                IconButton(.trash, label: "\(L.s("m4b.tele.tpl.remove")), \(t.label)", id: "telegram-tpl-remove-\(t.id)") { Task { await tele.removeTemplate(t.id) } }
                    .disabled(!idle)
            }
        }
        KitTextField(L.s("m4b.tele.tpl.labelHint"), text: $tele.templateLabel, id: "telegram-tpl-label")
            .padding(.vertical, Space.xs)
        HStack(spacing: Space.md) {
            KitTextField(L.s("m4b.tele.tpl.textHint"), text: $tele.templateText, id: "telegram-tpl-text", onSubmit: { Task { await tele.addTemplate() } })
            KitButton(L.s("m4b.tele.tpl.add"), icon: .plus, disabled: !idle || list.count >= TeleTemplate.max, id: "telegram-tpl-add") { Task { await tele.addTemplate() } }
        }
    }
}
