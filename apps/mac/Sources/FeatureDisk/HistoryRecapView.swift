import SwiftUI
import AppKit
import OrreryBridge
import OrreryUI

struct HistoryRecapView: View {
    @Bindable var recap: RecapModel
    let dismiss: () -> Void

    var body: some View {
        DialogCard(.history, title: L.s(recap.span == .week ? "recap.titleWeek" : "recap.title"), dismiss: dismiss, id: "recap") {
            HStack(spacing: Space.md) {
                Segmented(RecapSpan.allCases.map { ($0, L.s("recap.span.\($0.rawValue)")) }, selection: $recap.span, label: L.s("recap.span"), id: "recap-span")
                Spacer(minLength: 0)
                IconButton(.chevronUp, label: L.s("recap.prev"), id: "recap-prev") { recap.step(-1) }
                KitText(recap.day, .monoSmall, tone: .secondary).kitID("stat", "recap-day")
                IconButton(.chevronDown, label: L.s("recap.next"), id: "recap-next") { recap.step(1) }.disabled(recap.isToday)
            }
            .accessibilityElement(children: .contain)
            if let r = recap.result, recap.hasData {
                stats(r)
                if r.recap.perDay.count > 1 { rows(L.s("recap.byDay"), r.recap.perDay.map { ($0.day, $0.tokens, $0.cost) }) }
                rows(L.s("recap.byModel"), r.recap.models.map { (Format.shortModel($0.id) ?? $0.id, $0.tokens, $0.cost) })
                rows(L.s("recap.byProject"), r.recap.projects.map { (Format.lastPathComponent($0.id) ?? $0.id, $0.tokens, $0.cost) })
            } else {
                EmptyState(.history, title: L.s("recap.emptyTitle"), message: L.s("recap.emptyBody"))
            }
        } footer: {
            KitButton(L.s(recap.copied ? "recap.copied" : "recap.copy"), icon: recap.copied ? .check : .copy, variant: .ghost, disabled: !recap.hasData, id: "recap-copy", action: copy)
            KitButton(L.s("recap.saveCsv"), icon: .exportFile, variant: .ghost, disabled: !recap.hasData, id: "recap-csv") { save("claude-sessions-\(recap.fileTag).csv", recap.csv) }
            KitButton(L.s("recap.saveMd"), icon: .exportFile, variant: .ghost, disabled: !recap.hasData, id: "recap-md") { save("claude-recap-\(recap.fileTag).md", recap.markdown) }
            Spacer(minLength: 0)
            KitButton(L.s("recap.close"), variant: .primary, key: .cancel, id: "recap-close", action: dismiss)
        }
    }

    private func stats(_ r: CoreRecapResult) -> some View {
        let c = r.recap
        return HStack(spacing: Space.x4) {
            StatBlock(String(format: "$%.2f", c.cost), label: L.s("recap.cost"))
            StatBlock(Format.tokens(c.tokens.shown), label: L.s("recap.tokens"))
            StatBlock("\(max(c.sessionsSeen ?? 0, c.ended.count))", label: L.s("recap.sessions"))
            if let t = c.time { StatBlock(Format.duration(t.working / 1000), label: L.s("recap.working")) }
            if let p = r.previous, let pct = change(c, p) { StatBlock(pct, label: L.s("recap.vsPreviousLabel"), tone: .secondary) }
        }
        .accessibilityElement(children: .contain)
        .kitID("stat", "recap-stats")
    }

    private func change(_ c: CoreRecap, _ p: CorePeriodTotals) -> String? {
        guard p.tokens > 0 else { return nil }
        let pct = Int(((Double(c.tokens.shown) - Double(p.tokens)) / Double(p.tokens) * 100).rounded())
        return (pct > 0 ? "+" : "") + "\(pct)%"
    }

    private func rows(_ title: String, _ items: [(String, Int, Double)]) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            SectionLabel(title)
            ForEach(Array(items.enumerated()), id: \.offset) { _, it in
                HStack(spacing: Space.sm) {
                    KitText(it.0, .small, lines: 1).frame(maxWidth: .infinity, alignment: .leading)
                    KitText(Format.tokens(it.1), .monoSmall, tone: .secondary).frame(width: Size.statColumn, alignment: .trailing)
                    KitText(String(format: "$%.2f", it.2), .monoSmall, tone: .secondary).frame(width: Size.statColumn, alignment: .trailing)
                }
                .frame(height: Size.row - 6)
                .accessibilityElement(children: .combine)
            }
        }
    }

    private func copy() {
        guard let text = recap.markdown else { return }
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(text, forType: .string)
        recap.flashCopied()
    }

    private func save(_ name: String, _ text: String?) {
        guard let text, let path = SaveFile.path(name: name) else { return }
        try? text.write(toFile: path, atomically: true, encoding: .utf8)
    }
}
