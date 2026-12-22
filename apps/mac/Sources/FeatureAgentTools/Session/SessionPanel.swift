import SwiftUI
import OrreryUI

struct SessionPanel: View {
    let model: SessionToolsModel
    let others: [Checkout]

    var body: some View {
        VStack(spacing: 0) {
            ToolScroll {
                if let f = model.fail { ToolFailure(fail: f) }
                ToolHint(L.s("m9.session.hint"))
                if model.session == nil { InlineNote(L.s("m9.session.noSession"), tone: .secondary, icon: .info) }
                if let f = model.usage?.fail { ToolFailure(fail: f) { Task { await model.load() } } }
                if let u = model.usage?.value { ToolHint(L.f("m9.session.total", u.total)) }
                ToolLoad(state: model.items, retry: { Task { await model.load() } }) { list($0) }
                overlap
            }
            footer
        }
    }

    @ViewBuilder private func list(_ items: [ProjectExtension]) -> some View {
        if items.isEmpty { ToolHint(L.s("m9.session.empty")) }
        ForEach(items) { item in
            ToolRow(title: item.name, mono: true) {
                Tag(L.s(item.kind == "mcp" ? "m9.session.mcp" : "m9.session.plugin"))
                if !item.scope.isEmpty { Tag(item.scope) }
                Tag(L.s(model.wanted(item) ? "m9.on" : "m9.off"), tone: model.wanted(item) ? .status(.done) : .tertiary)
                if item.locked { Tag(L.s("m9.session.locked"), tone: .accent) }
                if model.wanted(item) != item.enabled { Tag(L.s("m9.session.draft"), tone: .status(.waiting)) }
                if item.kind == "mcp", let u = model.usage?.value {
                    Tag(L.f("m9.session.uses", u.uses(item.name)), tone: model.unused(item) ? .status(.waiting) : .tertiary)
                }
            } trailing: {
                if !item.locked {
                    KitSwitch(item.name, id: "project-\(item.id)", compact: true, isOn: Binding(get: { model.wanted(item) }, set: { _ in model.toggle(item) }))
                        .disabled(model.applying)
                }
            }
        }
    }

    @ViewBuilder private var overlap: some View {
        ToolHeading(L.s("m9.overlap.title"))
        ToolHint(L.s("m9.overlap.hint"))
        if others.isEmpty {
            ToolHint(L.s("m9.overlap.noOthers"))
        } else if let state = model.overlap {
            ToolLoad(state: state, rows: 2, retry: { Task { await model.scan(others) } }) { report($0) }
        } else {
            KitButton(L.f("m9.overlap.scan", min(others.count, SessionToolsModel.othersMax)), icon: .branch) { Task { await model.scan(others) } }
        }
    }

    @ViewBuilder private func report(_ r: OverlapReport) -> some View {
        KitButton(L.s("m9.overlap.again"), icon: .refresh) { Task { await model.scan(others) } }
        if r.skipped > 0 { InlineNote(L.f("m9.overlap.skipped", r.skipped), tone: .status(.waiting), icon: .info) }
        if r.overlaps.isEmpty { InlineNote(L.s("m9.overlap.none"), tone: .status(.done), icon: .check) }
        ForEach(r.overlaps) { o in
            ToolRow(title: "\(o.other.label) (\(o.branch ?? "?"))", detail: o.files.prefix(8).joined(separator: "\n"), mono: true) {
                Tag(L.f("m9.overlap.files", o.files.count), tone: .status(.waiting))
                dryTag(o)
            } trailing: {
                KitButton(L.s("m9.overlap.dry"), disabled: !model.canDryRun(o)) { Task { await model.dryRun(o) } }
            }
        }
    }

    @ViewBuilder private func dryTag(_ o: Overlap) -> some View {
        switch model.dry[o.id] {
        case nil: EmptyView()
        case .running: Tag(L.s("m9.overlap.running"), tone: .accent)
        case .clean: Tag(L.s("m9.overlap.clean"), tone: .status(.done))
        case .conflicts(let files): Tag(L.f("m9.overlap.conflicts", files.count), tone: .status(.error))
        case .failed(let f): Tag(f.message, tone: .status(.error))
        }
    }

    private var footer: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            ToolHint(L.s("m9.session.target"))
            HStack(spacing: Space.md) {
                KitButton(L.s("m9.session.offUnused"), disabled: !(model.items.value ?? []).contains { model.unused($0) && model.wanted($0) }) { model.offUnused() }
                Spacer(minLength: 0)
                KitButton(L.f("m9.session.apply", model.changes.count), variant: .primary, disabled: model.changes.isEmpty || model.applying) { Task { await model.apply() } }
            }
        }
        .padding(.horizontal, Space.x3)
        .padding(.vertical, Space.md)
        .hairline(.top)
    }
}
