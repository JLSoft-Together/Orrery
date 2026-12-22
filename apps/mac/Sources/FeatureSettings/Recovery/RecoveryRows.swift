import SwiftUI
import OrreryBridge
import OrreryUI

struct RestoreRows: View {
    let model: SettingsModel

    var body: some View {
        let restore = model.restore
        SettingsRow(L.s("m11.restore.row"), detail: L.s("m11.restore.hint")) {
            KitButton(L.s("m11.restore.pick"), icon: .history, disabled: restore.phase != .idle, id: "settings-backup-restore") {
                Task { await restore.pick() }
            }
        }
        .settingsFlash(model.flash == "backupRestore")
        if let key = restore.failure, restore.phase == .idle {
            InlineNote(L.s(key), tone: .status(.error), icon: .toolFailed)
                .padding(.vertical, Space.sm)
        }
        if let done = restore.done {
            SettingsRow(L.s("m11.restore.done"), detail: done.settings > 0 ? L.f("m14.restore.doneSettings", String(done.settings)) : L.s("m11.restore.doneHint")) {
                HStack(spacing: Space.md) {
                    if let dir = model.backupsFolder {
                        KitButton(L.s("m11.restore.showCopies"), icon: .folder, id: "settings-backup-copies") {
                            model.doors.reveal(URL(fileURLWithPath: dir, isDirectory: true))
                        }
                    }
                    if let restart = model.doors.restart {
                        KitButton(L.s("m13.restore.reopen"), icon: .refresh, variant: .primary, id: "settings-backup-reopen") { restart() }
                    } else {
                        KitButton(L.s("m11.restore.quit"), variant: .primary, id: "settings-backup-quit") { model.doors.quit() }
                    }
                }
            }
        }
    }
}

struct BugReportRows: View {
    let model: SettingsModel

    var body: some View {
        let bug = model.bug
        SettingsRow(L.s("m11.bug.row"), detail: L.s("m11.bug.hint")) {
            KitButton(L.s("m11.bug.create"), icon: .exportFile, disabled: bug.loading || bug.preview != nil, id: "settings-bug-report") {
                model.openBugReport()
            }
        }
        .settingsFlash(model.flash == "bugReport")
        if let key = bug.failure, bug.preview == nil {
            InlineNote(L.s(key), tone: .status(.error), icon: .toolFailed)
                .padding(.vertical, Space.sm)
        }
        if let s = bug.saved {
            InlineNote(savedText(s), tone: .secondary, icon: .done)
                .padding(.vertical, Space.sm)
        }
    }

    private func savedText(_ s: BugSaved) -> String {
        let base = L.f("m11.bug.saved", model.shortPath(s.path), String(s.files))
        guard s.cut + s.skipped > 0 else { return base }
        return "\(base) \(L.f("m11.bug.trimmed", String(s.cut), String(s.skipped)))"
    }
}

struct FileAccessRows: View {
    let model: SettingsModel

    var body: some View {
        let access = model.access
        ChannelGate(load: model.channels.load(FileAccessModel.channel)) { v in
            let on = v?.bool == true
            SettingsRow(L.s("m11.access.full"), detail: L.s("m11.access.fullHint")) {
                HStack(spacing: Space.md) {
                    Chip(L.s(on ? "m11.access.on" : "m11.access.off"), icon: on ? .shield : .idle, tone: on ? .status(.waiting) : .tertiary)
                    KitSwitch(L.s("m11.access.full"), id: "settings-full-access", isOn: Binding(get: { on }, set: { next in
                        Task { await access.setFull(next) }
                    }))
                    .disabled(access.busy)
                }
            }
        }
        .settingsFlash(model.flash == "fullAccess")
        SettingsRow(L.s("m11.access.grant"), detail: L.s("m11.access.grantHint")) {
            KitButton(L.s("m11.access.grantButton"), icon: .folder, disabled: access.busy, id: "settings-grant-folder") {
                Task { await access.grant() }
            }
        }
        SettingsRow(L.s("m11.access.forget"), detail: L.s("m11.access.forgetHint")) {
            KitButton(L.s("m11.access.forgetButton"), icon: .trash, disabled: access.busy, id: "settings-forget-grants") {
                access.askForget()
            }
        }
        .settingsFlash(model.flash == "forgetGrants")
        switch access.note {
        case .granted(let path): InlineNote(L.f("m11.access.granted", model.shortPath(path)), icon: .done).padding(.vertical, Space.sm)
        case .forgotten: InlineNote(L.s("m11.access.forgotten"), icon: .done).padding(.vertical, Space.sm)
        case .failed: InlineNote(L.s("set.actionFailed"), tone: .status(.error), icon: .toolFailed).padding(.vertical, Space.sm)
        case nil: EmptyView()
        }
    }
}

struct BridgeSetupRows: View {
    let model: SettingsModel

    var body: some View {
        let bridge = model.bridge
        ForEach(BridgeKind.allCases) { kind in
            ChannelGate(load: model.channels.load(kind.stateChannel)) { _ in
                row(kind, bridge.state(kind))
            }
            .settingsFlash(model.flash == kind.id)
        }
        if let key = bridge.failure {
            InlineNote(L.s(key), tone: .status(.error), icon: .toolFailed)
                .padding(.vertical, Space.sm)
        }
        InlineNote(L.s("m11.setup.file"), tone: .tertiary)
            .padding(.vertical, Space.sm)
    }

    private func row(_ kind: BridgeKind, _ state: BridgeState) -> some View {
        let bridge = model.bridge
        let detail = state == .other ? L.s("m11.setup.statusLine.other") : state == .unreadable ? L.s("m11.setup.err.unreadable") : L.s("m11.setup.\(kind.id).hint")
        return SettingsRow(L.s("m11.setup.\(kind.id)"), detail: detail) {
            HStack(spacing: Space.md) {
                chip(state)
                if state.canEnable {
                    KitButton(L.s("m11.setup.enable"), disabled: bridge.busy != nil, id: "settings-setup-\(kind.id)") {
                        Task { await bridge.enable(kind) }
                    }
                }
                if kind == .hooks && (state == .on || state == .partial) {
                    KitButton(L.s("m11.setup.disable"), disabled: bridge.busy != nil, id: "settings-setup-hooks-off") {
                        Task { await bridge.disableHooks() }
                    }
                }
            }
        }
    }

    private func chip(_ state: BridgeState) -> Chip {
        switch state {
        case .on: Chip(L.s("m11.setup.state.on"), icon: .done, tone: .status(.done))
        case .off: Chip(L.s("m11.setup.state.off"), icon: .idle, tone: .tertiary)
        case .partial: Chip(L.s("m11.setup.state.partial"), icon: .waiting, tone: .status(.waiting))
        case .other: Chip(L.s("m11.setup.state.other"), icon: .info, tone: .secondary)
        case .unreadable: Chip(L.s("m11.setup.state.unreadable"), icon: .toolFailed, tone: .status(.error))
        case .unknown: Chip(L.s("m11.setup.state.unknown"), icon: .offline, tone: .tertiary)
        }
    }
}
