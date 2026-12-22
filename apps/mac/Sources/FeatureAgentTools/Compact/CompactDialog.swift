import SwiftUI
import OrreryUI

public struct CompactDialog: View {
    public static let size = CGSize(width: 680, height: 540)
    let model: CompactModel

    public init(model: CompactModel) {
        self.model = model
    }

    public var body: some View {
        SizedDialog(.settings, title: L.s("compact.menu"), size: Self.size, dismiss: { model.close() }) {
            ToolScroll {
                ToolHint(L.s(model.busy ? "compact.busy" : "compact.hint"))
                if model.failed { InlineNote(L.s("compact.failed"), tone: .status(.error), icon: .toolFailed) }
                ToolLoad(state: model.handoff.files, rows: 3, retry: { Task { await model.handoff.load() } }) { list($0) }
            }
        } footer: {
            KitButton(L.s("action.close"), key: .cancel) { model.close() }
            Spacer(minLength: 0)
            KitButton(L.s("compact.slash"), disabled: model.busy || model.filling) { Task { await model.fillSlash() } }
            KitButton(L.s("compact.handoff"), icon: .run, variant: .primary, disabled: model.busy || model.filling) { Task { await model.fillHandoff() } }
        }
        .task { await model.load() }
    }

    @ViewBuilder private func list(_ files: [HandoffFile]) -> some View {
        if files.isEmpty { ToolHint(L.s("compact.empty")) }
        ForEach(files) { f in
            VStack(alignment: .leading, spacing: Space.xs) {
                ToolRow(title: f.name, detail: ToolText.size(f.bytes), mono: true) {
                    EmptyView()
                } trailing: {
                    KitButton(L.s("m9.handoff.preview"), icon: .read) { Task { await model.handoff.open(f.name) } }
                    KitButton(L.s("compact.resume"), icon: .run, disabled: HandoffResume.line(f.name) == nil || model.filling) { Task { await model.fillResume(f.name) } }
                }
                if model.handoff.selected == f.name, let state = model.handoff.preview {
                    ToolLoad(state: state, rows: 3, retry: { Task { await model.handoff.open(f.name) } }) { lines in
                        ToolMono(text: lines.joined(separator: "\n"))
                    }
                }
            }
        }
    }
}
