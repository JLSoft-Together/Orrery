import Foundation

enum PrefIndex {
    static let pages: [(SettingsPage, [String])] = [
        (.general, ["keyHints", "tips", "restore"]),
        (.workspace, ["autoSave", "minimap", "dim", "shell", "shellDone", "compactAuto", "clickMenu", "menuToast", "agentShim", "fileIcons", "dust", "foldMerged", "devPreviewAutoOpen", "freqCommands", "secretGuard"]),
        (.notify, ["toast", "sound", "quiet", "idle", "break", "stuck", "contextWarn", "costWarn", "budget"]),
        (.about, ["bugReportNudge"]),
    ]

    static let entries: [SettingsEntry] = pages.flatMap { page, ids in
        ids.compactMap { id in
            PrefDefs.def(id).map { SettingsEntry(id, page, $0.label, "\($0.id) \($0.key)") }
        }
    }
}
