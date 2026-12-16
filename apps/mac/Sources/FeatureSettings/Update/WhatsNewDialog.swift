import SwiftUI
import OrreryBridge
import OrreryUI

struct WhatsNewDialog: View {
    @Bindable var model: WhatsNewModel
    let dismiss: () -> Void

    private func count(_ n: Int) -> String { L.f(n == 1 ? "whatsNew.change.one" : "whatsNew.change.other", n) }

    var body: some View {
        DialogCard(.star, title: L.s("whatsNew.title"), dismiss: dismiss, id: "whats-new") {
            KitText(L.f("whatsNew.subtitle", model.version), .small, tone: .secondary)
            ScrollView {
                VStack(alignment: .leading, spacing: Space.md) {
                    ForEach(model.releases, id: \.version) { r in
                        KitAccordion(title(r), id: "whats-new-\(r.version)", isExpanded: Binding(get: { model.expanded.contains(r.version) }, set: { _ in model.toggle(r.version) })) {
                            VStack(alignment: .leading, spacing: Space.sm) {
                                ForEach(Array(r.items.enumerated()), id: \.offset) { _, item in
                                    HStack(alignment: .firstTextBaseline, spacing: Space.md) {
                                        KitText("-", .body, tone: .tertiary)
                                        KitText(model.text(item), .body).frame(maxWidth: .infinity, alignment: .leading)
                                    }
                                }
                            }
                        }
                    }
                }
            }
            .frame(maxHeight: Size.dialogList)
        } footer: {
            KitButton(L.s(model.allOpen ? "whatsNew.collapseAll" : "whatsNew.expandAll"), id: "whats-new-toggle-all") { model.toggleAll() }
            Spacer()
            KitButton(L.s("whatsNew.close"), variant: .primary, id: "whats-new-close", action: dismiss)
        }
    }

    private func title(_ r: ReleaseDto) -> String {
        let base = "\(r.version)  \(r.date)  \(count(r.items.count))"
        return model.isCurrent(r) ? "\(base)  \(L.s("whatsNew.current"))" : base
    }
}
