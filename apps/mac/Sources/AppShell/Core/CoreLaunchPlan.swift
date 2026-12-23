import Foundation
import OrreryBridge
@preconcurrency import OrreryFFI

struct CoreLaunchPlan: Equatable, Sendable {
    var legacy: [String: String]?
    var migrateBridges = false

    static func settled(bundle: URL?, home: URL, moveAsked: Bool) -> Bool {
        guard let bundle else { return false }
        if MoveToApplications.inApplications(bundle, home: home) { return true }
        return moveAsked && MoveToApplications.removableOriginal(bundle)
    }

    func afterPrepare(_ host: CoreHost) {
        guard let legacy else { return }
        switch host.importLegacy(legacy) {
        case .done(let added, let rejected): CoreLog.line("info", "prefs import: \(added) added, \(rejected) rejected")
        case .failed: CoreLog.line("warn", "prefs import failed")
        case .readOnly: CoreLog.line("warn", "prefs import skipped, file is read only")
        case .already, .nothing: break
        }
    }

    func afterBoot(_ host: CoreHost) {
        if migrateBridges { host.migrateBridges() }
    }
}
