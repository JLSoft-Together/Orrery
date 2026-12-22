import SwiftUI
import OrreryBridge
import OrreryUI

struct RemoteStatusLabel: View {
    let status: SessionStatus
    let text: String

    var body: some View {
        HStack(spacing: Space.xs) {
            KitIcon(Icon.status(status), size: .sm, tone: .status(status))
            KitText(text, .small, tone: .status(status))
        }
        .accessibilityElement(children: .combine)
    }
}

struct RemoteDialog: View {
    @Bindable var model: RemoteModel

    static let height = Size.row * 13

    var body: some View {
        if let tab = model.tab {
            DialogCard(.branch, title: L.s(tab == .pr ? "m3.tab.pr" : "m3.tab.issues"), dismiss: { model.close() }, size: .xl, id: "remote") {
                Segmented([(RemoteTab.pr, L.s("m3.tab.pr")), (RemoteTab.issues, L.s("m3.tab.issues"))], selection: Binding(get: { tab }, set: { next in Task { await model.open(next) } }), label: L.s("m3.tab.label"), id: "m3.remote.tabs")
                if let note = model.note {
                    InlineNote(note.text, tone: note.error ? .status(.error) : .secondary, icon: note.error ? .error : .done) { model.note = nil }
                }
                ScrollView {
                    VStack(alignment: .leading, spacing: Space.md) {
                        if model.branch == nil {
                            InlineNote(L.s("m3.pr.noBranch"))
                        } else if tab == .issues {
                            IssuesPanel(model: model)
                        } else if let form = model.form {
                            CreatePrPanel(model: model, form: form)
                        } else if model.logJob != nil {
                            CiLogPanel(model: model)
                        } else {
                            PrPanel(model: model)
                        }
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                }
                .frame(height: Self.height)
            } footer: {
                KitButton(L.s("m3.reload"), icon: .refresh, variant: .ghost, disabled: model.branch == nil || model.form != nil, id: "m3.remote.reload") {
                    Task { if tab == .issues { await model.loadIssues() } else { await model.load(ask: true) } }
                }
                Spacer(minLength: Space.md)
                KitButton(L.s("action.close"), variant: .ghost, key: .cancel) { model.close() }
            }
        }
    }
}

struct RemoteFailure: View {
    let error: CoreOpError
    let mask: (String) -> String
    let retry: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            InlineNote(RemoteText.error(error, mask: mask), tone: .status(.error), icon: .error)
            KitButton(L.s("action.retry"), icon: .refresh, id: "m3.retry", action: retry)
        }
    }
}
