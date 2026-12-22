import SwiftUI
import OrreryBridge
import OrreryUI

struct DataSection: View {
    @Bindable var model: SettingsModel

    var body: some View {
        SettingsRow(L.s("set.data.backup"), detail: L.s("set.data.backupHint")) {
            KitButton(L.s("set.data.export"), icon: .exportFile, disabled: model.channels.busy != nil) {
                model.channels.start("ccm:backup-export", [], then: .note)
            }
        }
        .settingsFlash(model.flash == "backup")
        RestoreRows(model: model)
        ChannelGate(load: model.channels.load("ccm:capture-get")) { v in
            let c = CaptureInfo(v)
            ValueRow(title: L.s("set.int.capture"), value: c.dir)
            if c.problem { InlineNote(L.s("set.int.captureMissing"), tone: .tertiary, icon: .info) }
        }
        .settingsFlash(model.flash == "capture")
        ChannelGate(load: model.channels.load("ccm:agentdata-state")) { v in
            let places = AgentPlace.list(v)
            if places.isEmpty {
                SettingsRow(L.s("set.data.agent"), detail: L.s("set.data.agentEmpty")) { EmptyView() }
            }
            ForEach(places) { p in
                ValueRow(title: p.agent, value: p.exists ? p.root : L.f("set.data.missing", p.root), detail: L.s("set.data.agent"))
            }
        }
        .settingsFlash(model.flash == "agentData")
        SettingsRow(L.s("set.data.disk"), detail: L.s("set.data.diskOpen")) { EmptyView() }
            .settingsFlash(model.flash == "disk")
    }
}
