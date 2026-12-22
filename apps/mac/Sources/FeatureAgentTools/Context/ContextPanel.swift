import SwiftUI
import OrreryUI

struct ContextPanel: View {
    let model: ContextModel

    var body: some View {
        ToolScroll {
            ToolLoad(state: model.sources, retry: { Task { await model.load() } }) { sources($0) }
            doctor
        }
    }

    @ViewBuilder private func sources(_ s: ContextSources) -> some View {
        ToolHint(L.f("m9.ctx.summary", ToolText.size(s.startBytes), s.files.count, s.mcp, s.plugins))
        if s.truncated { InlineNote(L.s("m9.ctx.truncated"), tone: .status(.waiting), icon: .info) }
        if s.files.isEmpty { ToolHint(L.s("m9.ctx.empty")) }
        ForEach(s.files) { f in
            ToolRow(title: ShortPath.of(f.path, root: model.root, home: s.home), mono: true) {
                Tag(f.kind)
                Tag(L.s(f.load == "start" ? "m9.ctx.atStart" : "m9.ctx.onDemand"), tone: f.load == "start" ? .accent : .tertiary)
            } trailing: {
                KitText(ToolText.size(f.bytes), .monoSmall, tone: .secondary)
            }
        }
    }

    @ViewBuilder private var doctor: some View {
        ToolHeading(L.s("m9.doctor.title"))
        ToolHint(L.s("m9.doctor.hint"))
        switch model.doctor {
        case nil:
            KitButton(L.s("m9.doctor.run"), icon: .help) { Task { await model.runDoctor() } }
        case let state?:
            ToolLoad(state: state, rows: 3, retry: { Task { await model.runDoctor() } }) { report in
                KitButton(L.s("m9.doctor.again"), icon: .refresh) { Task { await model.runDoctor() } }
                if report.findings.isEmpty { InlineNote(L.s("m9.doctor.none"), tone: .status(.done), icon: .check) }
                if report.truncated { InlineNote(L.s("m9.ctx.truncated"), tone: .status(.waiting), icon: .info) }
                ForEach(report.findings) { f in
                    let home = model.sources.value?.home ?? ""
                    ToolRow(title: "\(ShortPath.of(f.file, root: model.root, home: home)):\(f.line)", detail: f.text, mono: true) {
                        Tag(kindLabel(f.kind), tone: .status(.waiting))
                    } trailing: {
                        EmptyView()
                    }
                }
            }
        }
    }

    private func kindLabel(_ kind: String) -> String {
        let key = "m9.doctor.kind.\(kind)"
        let text = L.s(key)
        return text == key ? kind : text
    }
}
