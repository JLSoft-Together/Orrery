import SwiftUI
import OrreryUI

struct ForceWebCard: View {
    @Bindable var model: SettingsModel

    var body: some View {
        SectionLabel(L.s("set.preview.title"))
        ForEach(NativeRoutes.all, id: \.self) { route in
            SettingsRow(route) {
                KitToggle(route, id: "settings-force-web-\(route)", isOn: binding(route))
            }
        }
        InlineNote(L.s("set.preview.hint"), tone: .tertiary).padding(.vertical, Space.sm)
    }

    private func binding(_ route: String) -> Binding<Bool> {
        Binding(
            get: { model.forceWeb.contains(route) },
            set: { model.setForceWeb(route, on: $0) }
        )
    }
}
