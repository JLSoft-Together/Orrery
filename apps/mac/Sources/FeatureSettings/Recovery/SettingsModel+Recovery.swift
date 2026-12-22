import Foundation
import OrreryBridge
import OrreryUI

extension SettingsModel {
    static let setupOfferedKey = "ccm.mac.setup.offered.v1"

    var backupsFolder: String? {
        doors.dataDir().map { URL(fileURLWithPath: $0, isDirectory: true).appendingPathComponent("backups").path }
    }

    func shortPath(_ path: String) -> String {
        let home = doors.home
        guard home.count > 1, path == home || path.hasPrefix(home + "/") else { return path }
        return "~" + path.dropFirst(home.count)
    }

    public func openBugReport() {
        let locale = L.locale.identifier
        let text = BugDiagnostics.text(version: about.version, build: about.build, system: about.system, locale: locale, dataDir: doors.dataDir(), home: doors.home)
        Task { await bug.open(page: text) }
    }

    public func copyBugReport() {
        let read = doors.readClipboard
        Task { await bug.copy(read: read) }
    }

    public func offerSetup(fresh: Bool) async -> Bool {
        guard fresh, whatsNew.seen == nil, dialog == nil, defaults.object(forKey: Self.setupOfferedKey) == nil else { return false }
        await bridge.load()
        guard !bridge.pending.isEmpty, dialog == nil else { return false }
        defaults.set(true, forKey: Self.setupOfferedKey)
        open(.setup)
        return true
    }
}
