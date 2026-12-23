import SwiftUI
import OrreryBridge
import OrreryUI

public enum SettingsDialog: String, Sendable, Equatable {
    case shortcuts, whatsNew, update, setup, pairPhone, telegram
}

extension SettingsModel {
    public func open(_ d: SettingsDialog) {
        if dialog != nil, dialog != d { closeDialog() }
        if d == .whatsNew { whatsNew.present() }
        dialog = d
        switch d {
        case .pairPhone: Task { await pairSheet.open() }
        case .telegram: Task { await teleSheet.open() }
        default: break
        }
    }

    public func closeDialog() {
        if dialog == .whatsNew { whatsNew.markSeen() }
        if dialog == .pairPhone {
            pairSheet.close()
            if remoteLeaveDeferred { remote.leave() }
            remoteLeaveDeferred = false
        }
        if dialog == .telegram {
            teleSheet.close()
            if page == .telegram { enterSetup(page) }
        }
        dialog = nil
    }
}

public struct SettingsDialogLayer: View {
    @Bindable var model: SettingsModel

    public init(model: SettingsModel) {
        self.model = model
    }

    public var body: some View {
        switch model.dialog {
        case .shortcuts: ShortcutsDialog(shortcuts: model.shortcuts, prefs: model.prefs, dismiss: model.closeDialog)
        case .whatsNew: WhatsNewDialog(model: model.whatsNew, dismiss: model.closeDialog)
        case .update: UpdateDialog(model: model.update, dismiss: model.closeDialog)
        case .setup: SetupDialog(model: model, dismiss: model.closeDialog)
        case .pairPhone: PairPhoneSheet(sheet: model.pairSheet, dismiss: model.closeDialog)
        case .telegram: TelegramSheet(model: model, sheet: model.teleSheet, dismiss: model.closeDialog)
        case nil: EmptyView()
        }
    }
}
