import SwiftUI
import OrreryUI

struct HandoffPanel: View {
    let model: HandoffModel
    let prompts: PromptStore

    var body: some View {
        ToolScroll {
            ToolHeading(L.s("m9.handoff.title"))
            ToolHint(L.s("m9.handoff.hint"))
            ToolLoad(state: model.files, rows: 3, retry: { Task { await model.load() } }) { list($0) }
            ToolHeading(L.s("m9.prompts.title"))
            ToolHint(L.s("m9.prompts.hint"))
            HStack(spacing: Space.md) {
                KitButton(L.s("m9.prompts.import"), icon: .importFile, disabled: model.transferring) { Task { await model.importFile(prompts) } }
                KitButton(L.s("m9.prompts.export"), icon: .exportFile, disabled: model.transferring) { Task { await model.export(prompts) } }
            }
            note
        }
    }

    @ViewBuilder private func list(_ files: [HandoffFile]) -> some View {
        if files.isEmpty { ToolHint(L.s("m9.handoff.empty")) }
        ForEach(files) { f in
            VStack(alignment: .leading, spacing: Space.xs) {
                ToolRow(title: f.name, detail: Date(timeIntervalSince1970: f.modifiedAt / 1000).formatted(date: .abbreviated, time: .shortened), mono: true) {
                    Tag(ToolText.size(f.bytes))
                } trailing: {
                    KitButton(L.s("m9.handoff.preview"), icon: .read) { Task { await model.open(f.name) } }
                }
                if model.selected == f.name, let state = model.preview {
                    ToolLoad(state: state, rows: 3, retry: { Task { await model.open(f.name) } }) { lines in
                        ToolMono(text: lines.joined(separator: "\n"))
                    }
                }
            }
        }
    }

    @ViewBuilder private var note: some View {
        switch model.note {
        case nil: EmptyView()
        case .exported(let n): InlineNote(L.f("m9.prompts.exported", n), tone: .status(.done), icon: .check)
        case .imported(let added, let skipped): InlineNote(L.f("m9.prompts.imported", added, skipped), tone: .status(.done), icon: .check)
        case .invalid: InlineNote(L.s("m9.prompts.invalid"), tone: .status(.error), icon: .toolFailed)
        case .failed(let f): ToolFailure(fail: f)
        }
    }
}
