import SwiftUI
import OrreryBridge
import OrreryUI

enum PrefLabels {
    static func minutes(_ n: Int) -> String {
        if n == 0 { return L.s("control.off") }
        return n % 60 == 0 ? L.f("resources.hours", n / 60) : L.f("set.minutes", n)
    }

    static func seconds(_ n: Int) -> String {
        L.f("settings.seconds", String(n))
    }

    static func millis(_ ms: Int) -> String {
        let text = ms % 1000 == 0 ? String(ms / 1000) : String(format: "%.1f", Double(ms) / 1000)
        return L.f("settings.seconds", text)
    }

    static func dollars(_ n: Int) -> String {
        n == 0 ? L.s("control.off") : "$\(n)"
    }

    static func perDay(_ n: Int) -> String {
        n == 0 ? L.s("control.off") : "$\(n) \(L.s("settings.perDay"))"
    }

    static func tokens(_ n: Int) -> String {
        n == 0 ? L.s("control.off") : "\(n / 1000) \(L.s("settings.contextWarnUnit"))"
    }
}

struct PrefFlagRow: View {
    let model: SettingsModel
    let id: String
    var enabled = true
    var hint: String?

    var body: some View {
        if let d = PrefDefs.def(id) {
            SettingsRow(L.s(d.label), detail: PrefText.short(d), stacks: true) {
                KitSwitch(L.s(d.label), id: d.fieldID, isOn: Binding(
                    get: { model.prefs.flag(id) },
                    set: { model.prefs.setFlag(id, $0) }
                ))
                .disabled(!enabled)
            }
            .help(hint ?? PrefText.long(d) ?? "")
            .settingsFlash(model.flash == id)
        }
    }
}

struct PrefChoiceRow: View {
    let model: SettingsModel
    let id: String
    let label: (String) -> String

    var body: some View {
        if let d = PrefDefs.def(id), case .choice(let list, _) = d.kind {
            SettingsRow(L.s(d.label), detail: PrefText.short(d), stacks: true) {
                Segmented(list.map { ($0, label($0)) }, selection: Binding(
                    get: { model.prefs.choice(id) },
                    set: { model.prefs.setChoice(id, $0) }
                ), id: d.fieldID)
            }
            .help(PrefText.long(d) ?? "")
            .settingsFlash(model.flash == id)
        }
    }
}

struct PrefCountRow: View {
    let model: SettingsModel
    let id: String
    let label: (Int) -> String

    var body: some View {
        if let d = PrefDefs.def(id), case .count(let list, _) = d.kind {
            SettingsRow(L.s(d.label), detail: PrefText.short(d), stacks: true) {
                Segmented(list.map { ($0, label($0)) }, selection: Binding(
                    get: { model.prefs.count(id) },
                    set: { model.prefs.setCount(id, $0) }
                ), id: d.fieldID)
            }
            .help(PrefText.long(d) ?? "")
            .settingsFlash(model.flash == id)
        }
    }
}

struct PrefTimeRow: View {
    let model: SettingsModel
    let id: String
    var enabled = true

    var body: some View {
        if let d = PrefDefs.def(id) {
            SettingsRow(L.s(d.label)) {
                HStack(spacing: Space.sm) {
                    IconButton(.minus, label: L.s(d.label), id: "\(d.fieldID).down") {
                        model.prefs.shiftTime(id, by: -PrefDefs.timeStepMinutes)
                    }
                    KitText(model.prefs.time(id), .mono, tone: .primary)
                        .padding(.horizontal, Space.sm)
                    IconButton(.plus, label: L.s(d.label), id: "\(d.fieldID).up") {
                        model.prefs.shiftTime(id, by: PrefDefs.timeStepMinutes)
                    }
                }
                .opacity(enabled ? 1 : 0.45)
                .disabled(!enabled)
            }
            .settingsFlash(model.flash == id)
        }
    }
}

enum PrefText {
    static func short(_ d: PrefDef) -> String? {
        let key = "set2.short.\(d.id)"
        let s = L.s(key)
        return s == key ? d.hint.map { L.s($0) } : s
    }

    static func long(_ d: PrefDef) -> String? {
        d.hint.map { L.s($0) }
    }
}
