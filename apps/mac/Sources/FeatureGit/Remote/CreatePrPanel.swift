import SwiftUI
import OrreryBridge
import OrreryUI

struct CreatePrPanel: View {
    @Bindable var model: RemoteModel
    let form: PrForm

    var body: some View {
        KitText(L.s("m3.create.head"), .bodyStrong)
        FieldGroup(L.s("m3.create.titleLabel")) {
            KitTextField(L.s("m3.create.titleHint"), text: field(\.title), id: "m3.create.title")
        }
        FieldGroup(L.s("m3.create.bodyLabel")) {
            KitTextArea(L.s("m3.create.bodyHint"), text: field(\.body), disabled: form.creating, id: "m3.create.body", minLines: 4, maxLines: 8) {}
        }
        FieldGroup(L.s("m3.create.baseLabel")) {
            switch form.bases {
            case .idle, .loading:
                ShimmerRows(count: 1)
            case .failed(let e):
                InlineNote(RemoteText.error(e, mask: model.mask), tone: .status(.error), icon: .error)
            case .ready(let bases):
                LazyVGrid(columns: [GridItem(.adaptive(minimum: Size.row * 5), alignment: .leading)], alignment: .leading, spacing: Space.sm) {
                    ForEach(bases.choices(head: form.head), id: \.self) { name in
                        FilterChip(name, icon: .branch, selected: form.base == name) { model.form?.base = name }
                    }
                }
            }
        }
        KitText(L.f("m3.create.confirm", form.head, form.base ?? ""), .small, tone: .secondary, lines: 3)
        if let e = form.error {
            InlineNote(RemoteText.error(e, mask: model.mask), tone: .status(.error), icon: .error)
        }
        HStack(spacing: Space.md) {
            Spacer(minLength: 0)
            KitButton(L.s("action.cancel"), variant: .ghost, disabled: form.creating, id: "m3.create.cancel") { model.cancelCreate() }
            KitButton(L.s(form.creating ? "m3.create.creating" : "m3.create.submit"), icon: .plus, variant: .primary, disabled: !form.ready, id: "m3.create.submit") { Task { await model.create() } }
        }
    }

    private func field(_ path: WritableKeyPath<PrForm, String>) -> Binding<String> {
        Binding(get: { model.form?[keyPath: path] ?? "" }, set: { model.form?[keyPath: path] = $0 })
    }
}
