import SwiftUI
import OrreryBridge
import OrreryUI

public enum SettingsDialog: String, Sendable, Equatable {
    case shortcuts, whatsNew, update, setup
}

extension SettingsModel {
    public func open(_ d: SettingsDialog) {
        if d == .whatsNew { whatsNew.present() }
        dialog = d
    }

    public func closeDialog() {
        if dialog == .whatsNew { whatsNew.markSeen() }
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
        case nil: EmptyView()
        }
    }
}
