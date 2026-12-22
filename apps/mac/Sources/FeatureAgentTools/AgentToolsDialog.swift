import SwiftUI
import OrreryUI

public struct AgentToolsDialog: View {
    public static let size = CGSize(width: 820, height: 640)
    @Bindable var model: AgentToolsModel
    let prompts: PromptStore
    let dismiss: () -> Void

    public init(model: AgentToolsModel, prompts: PromptStore, dismiss: @escaping () -> Void) {
        self.model = model
        self.prompts = prompts
        self.dismiss = dismiss
    }

    public var body: some View {
        ZStack {
            SizedDialog(.settings, title: L.s("m9.title"), size: Self.size, dismiss: close) {
                VStack(alignment: .leading, spacing: 0) {
                    VStack(alignment: .leading, spacing: Space.sm) {
                        Segmented(AgentTab.allCases.map { ($0, L.s("m9.tab.\($0.rawValue)")) }, selection: $model.tab, label: L.s("m9.title"), id: "agentTools")
                        KitText(L.f("m9.project", model.root), .monoSmall, tone: .tertiary, truncation: .middle)
                    }
                    .padding(.horizontal, Space.x3)
                    .padding(.top, Space.lg)
                    panel.frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
                }
            } footer: {
                Spacer(minLength: 0)
                KitButton(L.s("action.close"), key: .cancel, action: close)
            }
            confirm
        }
        .task(id: model.loadKey) { await model.load() }
    }

    private func close() {
        model.closing()
        dismiss()
    }

    @ViewBuilder private var panel: some View {
        switch model.tab {
        case .notes: NotesPanel(model: model.notes)
        case .context: ContextPanel(model: model.context)
        case .perm: PermPanel(model: model.perm)
        case .extensions: ExtensionsPanel(model: model.extensions)
        case .session: SessionPanel(model: model.tools, others: model.others)
        case .handoff: HandoffPanel(model: model.handoff, prompts: prompts) { model.resumeHandoff?(model.root, $0) }
        case .attach: AttachPanel(model: model.attach, dismiss: close)
        }
    }

    @ViewBuilder private var confirm: some View {
        let notes = model.notes
        let ext = model.extensions
        if model.tab == .notes, let what = notes.confirm {
            ConfirmCard(
                .info,
                title: L.s(what == .overwrite ? "m9.notes.overwriteTitle" : "m9.notes.reloadTitle"),
                message: L.f(what == .overwrite ? "m9.notes.overwriteBody" : "m9.notes.reloadBody", notes.root),
                confirmTitle: L.s(what == .overwrite ? "m9.notes.overwrite" : "m9.notes.discard"),
                confirm: { Task { await notes.confirmed() } },
                cancel: { notes.confirm = nil }
            )
        } else if model.tab == .extensions, let name = ext.loginAsk {
            ConfirmCard(
                .info, title: L.f("m9.mcp.loginTitle", name), message: L.s("m9.mcp.loginBody"),
                preview: ["claude mcp login \(name)"], confirmTitle: L.s("m9.mcp.login"), destructive: false,
                confirm: { Task { await ext.confirmLogin() } }, cancel: { ext.cancelLogin() }
            )
        }
    }
}
