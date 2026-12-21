import SwiftUI
import AppKit
import OrreryBridge
import OrreryUI

struct PromptSearchCard: View {
    @Bindable var model: PromptSearchModel
    let liveRow: (String) -> HistoryRow?
    let open: (String) -> Void
    let resume: (PromptHit) -> Void
    let resumeReason: (PromptHit) -> String?
    @State private var copied: String?

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            controls
            status
            if model.phase == .failed {
                InlineNote(L.s("history.ps.failed"), tone: .status(.error), icon: .error)
            } else if !model.running, model.phase != .idle, model.hits.isEmpty, model.phase != .cancelled {
                KitText(L.s("history.ps.none"), .caption, tone: .tertiary).kitID("empty", "history-prompt-search")
            }
            if !model.hits.isEmpty {
                VStack(spacing: 0) {
                    ForEach(model.hits) { hit in
                        HitRow(hit: hit, terms: model.terms, live: liveRow(hit.sessionId), copied: copied == hit.sessionId, open: open, resume: resume, reason: resumeReason(hit), copy: { copyId(hit.sessionId) })
                        Divider()
                    }
                }
                .accessibilityElement(children: .contain)
                .accessibilityLabel(L.s("history.ps.results"))
                .kitID("list", "history-prompt-search")
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private var controls: some View {
        HStack(spacing: Space.md) {
            KitTextField(L.s("history.ps.placeholder"), text: $model.query, icon: .search, id: "history-prompt-search", onKey: { key in
                switch key {
                case .submit:
                    model.run()
                    return true
                case .cancel:
                    model.cancel()
                    return model.phase == .cancelled
                default: return false
                }
            })
            Segmented(PromptSearchModel.ranges.map { ($0, $0 == 0 ? L.s("history.ps.allTime") : L.f("history.ps.days", $0)) }, selection: $model.days, label: L.s("history.ps.range"), id: "history-prompt-range")
                .fixedSize()
            if model.running {
                KitButton(L.s("history.ps.cancel"), icon: .close, variant: .secondary, id: "history-prompt-cancel") { model.cancel() }
            } else {
                KitButton(L.s("history.ps.search"), icon: .search, variant: .secondary, disabled: !model.canRun, id: "history-prompt-go") { model.run() }
            }
        }
        .onChange(of: model.days) { _, _ in model.rerunIfActive() }
    }

    @ViewBuilder private var status: some View {
        let text = statusText
        if !text.isEmpty {
            VStack(alignment: .leading, spacing: Space.xs) {
                HStack(spacing: Space.sm) {
                    KitIcon(statusIcon, size: .sm, tone: model.phase == .failed ? .status(.error) : .tertiary)
                    KitText(text, .caption, tone: model.phase == .failed ? .status(.error) : .tertiary)
                }
                if model.running { Meter(fraction: model.progress, tone: .accent, width: 200) }
            }
            .accessibilityElement(children: .combine)
            .accessibilityAddTraits(.updatesFrequently)
            .kitID("status", "history-prompt-search")
        }
    }

    private var statusIcon: Icon {
        switch model.phase {
        case .running: .refresh
        case .failed: .error
        case .cancelled: .stop
        default: .done
        }
    }

    private var statusText: String {
        switch model.phase {
        case .idle: ""
        case .running: model.filesTotal > 0 ? L.f("history.ps.scanning", model.filesDone, model.filesTotal) : L.s("history.ps.listing")
        case .done: L.f(model.hits.count == 1 ? "history.ps.found.one" : "history.ps.found", model.hits.count, model.filesTotal)
        case .capped: L.f("history.ps.capped", model.hits.count)
        case .cancelled: L.s("history.ps.cancelled")
        case .failed: L.s("history.ps.failedShort")
        }
    }

    private func copyId(_ id: String) {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(id, forType: .string)
        copied = id
    }
}

struct HitRow: View {
    let hit: PromptHit
    let terms: [String]
    let live: HistoryRow?
    let copied: Bool
    let open: (String) -> Void
    let resume: (PromptHit) -> Void
    let reason: String?
    let copy: () -> Void

    private var title: String {
        if let t = hit.title, !t.isEmpty { return t }
        return Format.lastPathComponent(hit.cwd) ?? hit.cwd
    }

    var body: some View {
        VStack(alignment: .leading, spacing: Space.xs) {
            HStack(spacing: Space.md) {
                VStack(alignment: .leading, spacing: Space.xxs) {
                    KitText(title, .smallStrong)
                    HStack(spacing: Space.md) {
                        KitText(hit.cwd, .caption, tone: .tertiary, truncation: .middle)
                        if let b = hit.gitBranch, !b.isEmpty { KitText(b, .caption, tone: .tertiary) }
                        KitText(Format.age(hit.lastAt), .caption, tone: .tertiary)
                        KitText(L.f("history.ps.matches", hit.matches), .caption, tone: .tertiary)
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                actions
            }
            ForEach(Array(hit.snippets.enumerated()), id: \.offset) { _, s in
                Snippet(text: s, terms: terms)
            }
        }
        .padding(.vertical, Space.md)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(HistoryA11y.hitLabel(hit, title: title))
        .kitID("row", "history-prompt-\(hit.sessionId)")
    }

    @ViewBuilder private var actions: some View {
        HStack(spacing: Space.sm) {
            if let live {
                KitButton(L.s("history.open"), variant: .ghost, id: "history-prompt-open") { open(live.id) }
                    .accessibilityLabel(L.f("history.open.for", title))
            } else {
                if let reason { KitText(L.s(reason), .caption, tone: .tertiary, lines: 1) }
                KitButton(L.s("history.resume"), variant: .ghost, disabled: reason != nil, id: "history-prompt-resume") { resume(hit) }
                    .accessibilityLabel(L.f("history.resume.for", title))
            }
            KitButton(copied ? L.s("history.ps.copied") : L.s("history.ps.copyId"), icon: copied ? .done : .copy, variant: .ghost, id: "history-prompt-copy", action: copy)
                .accessibilityLabel(L.f("history.ps.copyFor", title))
        }
    }
}

struct Snippet: View {
    @Environment(ThemeStore.self) private var theme
    let text: String
    let terms: [String]

    var body: some View {
        let p = theme.palette
        let parts = PromptHighlight.segments(text, terms: terms)
        parts.reduce(Text("")) { acc, seg in
            acc + (seg.hit ? Text(seg.text).bold().foregroundColor(p.accent.color) : Text(seg.text).foregroundColor(p.ink2.color))
        }
        .kitFont(.small)
        .lineLimit(3)
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.leading, Space.md)
        .accessibilityLabel(text)
    }
}
