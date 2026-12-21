import SwiftUI
import OrreryBridge
import OrreryUI

struct NotifyPage: View {
    @Bindable var model: SettingsModel

    var body: some View {
        SetGroup(L.s("settingsV79.channels")) {
            SettingsRow(L.s("settings.notify"), detail: model.notificationsBlocked ? L.s("set.notify.blocked") : L.s("set2.short.notifications")) {
                KitSwitch(L.s("settings.notify"), id: "settings.field.ccm.notify", isOn: $model.notifications)
            }
            .help([L.s("settings.notify.detail"), L.s("set.notify.osHint")].joined(separator: " "))
            .settingsFlash(model.flash == "notifications")
            PrefFlagRow(model: model, id: "notifyGroup")
            NotifyChannelsSection(model: model)
            SettingsRow(L.s("set.notify.clash"), detail: L.s("set.notify.clashHint")) {
                KitSwitch(L.s("set.notify.clash"), id: "settings.field.ccm.notify.clash", isOn: $model.clashToast)
            }
            .settingsFlash(model.flash == "clashToast")
        }
        SetGroup(L.s("settingsV79.eventsTitle")) {
            NotifyEventsSection(model: model)
                .settingsFlash(model.flash == "events")
        }
        SetGroup(L.s("settingsV79.soundGroup")) {
            NotifySoundSection(model: model)
        }
        SetGroup(L.s("set2.group.reminders")) {
            PrefFlagRow(model: model, id: "break", hint: L.f("settings.breakHint", PrefDefs.breakMinutes))
            PrefCountRow(model: model, id: "idle", label: PrefLabels.minutes)
            PrefCountRow(model: model, id: "stuck", label: PrefLabels.minutes)
        }
        StatusLine(store: model.channels)
        SetAdvanced(model: model, page: .notify) {
            PrefCountRow(model: model, id: "contextWarn", label: PrefLabels.tokens)
            PrefCountRow(model: model, id: "costWarn", label: PrefLabels.dollars)
            PrefCountRow(model: model, id: "budget", label: PrefLabels.perDay)
        }
    }
}
