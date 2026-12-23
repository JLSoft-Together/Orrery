import SwiftUI
import OrreryBridge
import OrreryUI

struct NotifyPage: View {
    @Bindable var model: SettingsModel

    var body: some View {
        VStack(alignment: .leading, spacing: Dim.SettingsPage.sectionGap) {
            switch model.tab {
            case "quiet": quiet
            case "remind": remind
            case "push": push
            default: events
            }
            StatusLine(store: model.channels)
        }
    }

    @ViewBuilder private var events: some View {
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
            PrefFlagRow(model: model, id: "sound")
        }
    }

    private var quiet: some View {
        SetGroup(L.s("k1.tab.quiet")) {
            NotifyQuietSection(model: model)
            PrefCountRow(model: model, id: "idle", label: PrefLabels.minutes)
        }
    }

    private var remind: some View {
        SetGroup(L.s("set2.group.reminders")) {
            PrefFlagRow(model: model, id: "break", hint: L.f("settings.breakHint", PrefDefs.breakMinutes))
            PrefCountRow(model: model, id: "stuck", label: PrefLabels.minutes)
            PrefCountRow(model: model, id: "contextWarn", label: PrefLabels.tokens)
            PrefCountRow(model: model, id: "budget", label: PrefLabels.perDay)
        }
    }

    private var push: some View {
        SetGroup(L.s("set.notify.phone")) {
            ChannelGate(load: model.channels.load("ccm:phone-state")) { v in PhonePushSection(v: v) }
                .settingsFlash(model.flash == "phone")
        }
    }
}

struct PhonePushSection: View {
    let v: JSONValue?

    var body: some View {
        SettingsRow(L.s("set.phone.enabled")) { YesNo(on: v?["enabled"]?.bool ?? false) }
        SettingsRow(L.s("set.phone.configured")) { YesNo(on: v?["configured"]?.bool ?? false) }
        ValueRow(title: L.s("set.phone.channel"), value: v?["channel"]?.string ?? "ntfy")
        ValueRow(title: L.s("set.phone.idle"), value: L.f("set.minutes", v?["idleMinutes"]?.int ?? 0))
    }
}
