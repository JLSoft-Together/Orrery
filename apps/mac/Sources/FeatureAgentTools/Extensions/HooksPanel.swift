import SwiftUI
import OrreryUI

struct HooksPanel: View {
    let model: ExtensionsModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            ToolHeading(L.s("m9.hooks.title"))
            ToolHint(L.s("m9.hooks.hint"))
            ToolLoad(state: model.hooks, rows: 3, retry: { Task { await model.loadHooks() } }) { list($0) }
        }
    }

    @ViewBuilder private func list(_ h: HookList) -> some View {
        if h.disableAll { InlineNote(L.s("m9.hooks.disableAll"), tone: .status(.waiting), icon: .info) }
        ForEach(h.unreadable, id: \.self) { source in
            InlineNote(L.f("m9.hooks.unreadable", sourceLabel(source)), tone: .status(.error), icon: .toolFailed)
        }
        if h.rows.isEmpty { ToolHint(L.s("m9.hooks.empty")) }
        ForEach(h.rows) { row in
            VStack(alignment: .leading, spacing: Space.xs) {
                ToolRow(title: row.text, mono: true) {
                    Tag(row.event, mono: true)
                    if let m = row.matcher { Tag(String(m.prefix(40)), mono: true) }
                    Tag(sourceLabel(row.source))
                    if let p = row.plugin { Tag(p) }
                    if row.orrery { Tag("Orrery", tone: .accent) }
                    Tag(L.s(row.enabled ? "m9.on" : "m9.off"), tone: row.enabled ? .status(.done) : .tertiary)
                } trailing: {
                    if row.testable {
                        KitButton(L.s("m9.hooks.test"), icon: .run, disabled: model.busy != nil) { Task { await model.test(row) } }
                    }
                    if row.toggleable {
                        KitSwitch("\(row.event) \(row.text)", id: "hook-\(row.id)", compact: true, isOn: Binding(get: { row.enabled }, set: { _ in Task { await model.toggle(row) } }))
                            .disabled(model.busy != nil)
                    }
                }
                if let ran = model.ran[row.id] { result(ran) }
            }
        }
    }

    @ViewBuilder private func result(_ r: HookRun) -> some View {
        let code = r.code.map(String.init) ?? "-"
        if r.timedOut {
            InlineNote(L.f("m9.hooks.timeout", r.ms), tone: .status(.error), icon: .toolFailed)
        } else {
            InlineNote(L.f(r.ok ? "m9.hooks.ranOk" : "m9.hooks.ranFail", code, r.ms), tone: .status(r.ok ? .done : .error), icon: r.ok ? .check : .toolFailed)
        }
        if !r.output.isEmpty { ToolMono(text: r.output, lines: 20) }
        if r.truncated { ToolHint(L.s("m9.hooks.truncated")) }
    }

    private func sourceLabel(_ source: String) -> String {
        ["user", "project", "local", "plugin"].contains(source) ? L.s("m9.source.\(source)") : source
    }
}
