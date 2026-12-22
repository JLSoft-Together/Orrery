import SwiftUI
import OrreryBridge
import OrreryUI

struct NotifyChannelsSection: View {
    let model: SettingsModel

    var body: some View {
        let prefs = model.prefs
        let toast = prefs.flag("toast")
        PrefFlagRow(model: model, id: "toast")
        SettingsRow(L.s("settings.toastTest.action")) {
            KitButton(L.s("settings.toastTest.action"), icon: .send, disabled: !toast || model.channels.busy != nil, id: "settings.field.testToast") {
                model.channels.start("ccm:notify-test", [], then: .note)
            }
        }
        .settingsFlash(model.flash == "testToast")
        if toast && !model.notifications {
            InlineNote(L.s("settings.toastHealth.appOff"), tone: .status(.error), icon: .toolFailed)
                .padding(.vertical, Space.sm)
                .kitID("banner", "settings-notify-health")
        }
    }
}

struct NotifyEventsSection: View {
    let model: SettingsModel

    private let colWidth: CGFloat = 72

    var body: some View {
        let prefs = model.prefs
        VStack(alignment: .leading, spacing: Space.sm) {
            HStack(spacing: Space.md) {
                KitText(L.s("settingsV79.colEvent"), .small, tone: .tertiary).frame(maxWidth: .infinity, alignment: .leading)
                KitText(L.s("settingsV79.colToast"), .small, tone: .tertiary).frame(width: colWidth)
                KitText(L.s("settingsV79.colApp"), .small, tone: .tertiary).frame(width: colWidth)
            }
            ForEach(PrefDefs.notifyKinds, id: \.kind) { row in
                HStack(spacing: Space.md) {
                    let title = L.s("settingsV79.events.\(row.kind)")
                    let hint = L.s("settings.toastKind.\(row.kind)")
                    VStack(alignment: .leading, spacing: Space.xxs) {
                        KitText(title, .body)
                        if hint != title { KitText(hint, .small, tone: .tertiary, lines: 2) }
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                    cell(row.toast, enabled: prefs.flag("toast"), kind: row.kind)
                    if let app = row.app {
                        cell(app, enabled: prefs.flag("notifyEnable"), kind: row.kind)
                    } else {
                        KitText("-", .small, tone: .tertiary).frame(width: colWidth)
                    }
                }
                .settingsFlash(model.flash == "event-\(row.kind)")
            }
        }
        .padding(.vertical, Space.md)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(L.s("settingsV79.eventsTitle"))
        .kitID("table", "settings-notify")
    }

    private func cell(_ id: String, enabled: Bool, kind: String) -> some View {
        let d = PrefDefs.def(id)
        return KitCheckbox(L.s("settingsV79.events.\(kind)"), id: d?.fieldID ?? id, showsLabel: false, isOn: Binding(
            get: { model.prefs.flag(id) },
            set: { model.prefs.setFlag(id, $0) }
        ))
        .frame(width: colWidth)
        .disabled(!enabled)
    }
}

struct NotifySoundSection: View {
    let model: SettingsModel

    var body: some View {
        let quiet = model.prefs.flag("quiet")
        PrefFlagRow(model: model, id: "sound")
        PrefFlagRow(model: model, id: "quiet")
        PrefTimeRow(model: model, id: "quietFrom", enabled: quiet)
        PrefTimeRow(model: model, id: "quietTo", enabled: quiet)
    }
}

