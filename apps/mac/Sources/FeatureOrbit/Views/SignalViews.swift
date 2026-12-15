import SwiftUI
import OrreryBridge
import OrreryUI

public struct AwayBanner: View {
    let summary: AwaySummary
    let open: (SessionRef) -> Void
    let dismiss: () -> Void

    public init(summary: AwaySummary, open: @escaping (SessionRef) -> Void, dismiss: @escaping () -> Void) {
        self.summary = summary
        self.open = open
        self.dismiss = dismiss
    }

    public var body: some View {
        Banner(.away, title: L.f("away.title", summary.minutes), close: dismiss) {
            FlowRow(spacing: Space.xs) {
                group(summary.waiting, key: "away.waiting", status: .waiting)
                if !summary.repeated.isEmpty {
                    ToneChip(L.f("away.repeated", summary.repeated.count), icon: .alarm, tone: .status(.error))
                    ForEach(summary.repeated.prefix(3)) { r in
                        KitButton(L.f("away.repeated.item", r.title, r.count), variant: .ghost) { open(r.ref) }
                    }
                    if summary.repeated.count > 3 { KitText(L.f("away.more", summary.repeated.count - 3), .small, tone: .tertiary) }
                }
                group(summary.failed, key: "away.failed", status: .error)
                group(summary.done, key: "away.done", status: .done)
                ForEach(facts, id: \.self) { KitText($0, .small, tone: .secondary) }
            }
        } actions: {
            EmptyView()
        }
    }

    @ViewBuilder private func group(_ entries: [AwayEntry], key: String, status: SessionStatus) -> some View {
        if !entries.isEmpty {
            ToneChip(L.f(key, entries.count), icon: Icon.status(status), tone: .status(status))
            ForEach(entries.prefix(3)) { e in
                KitButton(e.title, variant: .ghost) { open(e.ref) }
            }
            if entries.count > 3 { KitText(L.f("away.more", entries.count - 3), .small, tone: .tertiary) }
        }
    }

    private var facts: [String] {
        let f = summary.facts
        var out: [String] = []
        if f.started > 0 { out.append(L.f("away.started", f.started)) }
        if f.ended > 0 { out.append(L.f("away.ended", f.ended)) }
        if f.completedAgents > 0 { out.append(L.f("away.agentsDone", f.completedAgents)) }
        if f.failedAgents > 0 { out.append(L.f("away.agentsFailed", f.failedAgents)) }
        if f.compactions > 0 { out.append(L.f("away.compactions", f.compactions)) }
        if let d = summary.limitDelta { out.append(L.f("away.limit", d)) }
        return out
    }
}

public struct PortConflictBanner: View {
    let conflict: PortConflict
    let more: Int
    let sessionTitle: String?
    let holderTitle: String?
    let view: () -> Void
    let ignore: () -> Void

    public init(conflict: PortConflict, more: Int, sessionTitle: String?, holderTitle: String?, view: @escaping () -> Void, ignore: @escaping () -> Void) {
        self.conflict = conflict
        self.more = more
        self.sessionTitle = sessionTitle
        self.holderTitle = holderTitle
        self.view = view
        self.ignore = ignore
    }

    public var body: some View {
        Banner(.port, title: title, tone: .status(.waiting)) {
            HStack(spacing: Space.sm) {
                if let s = sessionTitle { KitText(L.f("port.failedIn", s), .small, tone: .secondary) }
                AgeText(date: conflict.atDate)
                if more > 0 { KitText(L.f("away.more", more), .small, tone: .tertiary) }
            }
        } actions: {
            KitButton(L.s("port.view"), icon: .openPane, action: view)
            KitButton(L.s("port.ignore"), variant: .ghost, action: ignore)
        }
    }

    private var title: String {
        guard let h = conflict.holder else { return L.f("port.title.unknown", conflict.port) }
        let who = holderTitle.map { "\(h.name), \($0)" } ?? h.name
        return L.f("port.title", conflict.port, who, h.pid)
    }
}

public struct SessionNoteDialog: View {
    let title: String
    @Binding var text: String
    let hasNote: Bool
    let save: () -> Void
    let delete: () -> Void
    let cancel: () -> Void

    public init(title: String, text: Binding<String>, hasNote: Bool, save: @escaping () -> Void, delete: @escaping () -> Void, cancel: @escaping () -> Void) {
        self.title = title
        self._text = text
        self.hasNote = hasNote
        self.save = save
        self.delete = delete
        self.cancel = cancel
    }

    public var body: some View {
        DialogCard(.comment, title: L.f("note.dialog.title", title), dismiss: cancel) {
            FieldGroup(L.s("note.title")) {
                KitTextArea(L.s("note.placeholder"), text: $text, submit: save)
                    .frame(minHeight: Size.noteField)
                KitText(L.f("note.count", text.count, NoteRules.maxLength), .caption, tone: text.count > NoteRules.maxLength ? .status(.error) : .tertiary)
            }
        } footer: {
            if hasNote { KitButton(L.s("note.delete"), icon: .close, variant: .ghost, action: delete) }
            Spacer(minLength: Space.md)
            KitButton(L.s("note.cancel"), variant: .ghost, key: .cancel, action: cancel)
            KitButton(L.s("note.save"), variant: .primary, shortcut: Shortcut("↩", .command), key: .confirm, action: save)
        }
    }
}
