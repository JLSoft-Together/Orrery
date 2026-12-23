import AppKit
import Foundation
import OrreryBridge
@preconcurrency import OrreryFFI
import OrreryUI

enum ReleaseBuild {
    static var compiled: Bool {
        #if DEBUG || ORRERY_E2E
        false
        #else
        true
        #endif
    }
}

struct FirstRun: Sendable {
    enum Stop: Equatable, Sendable {
        case portInUse(UInt16)
        case diskFull(String)
        case backupFailed(reason: String, dir: String)
    }

    struct Legacy: Equatable, Sendable {
        var values: [String: String]?
        var readable: Bool
    }

    static let portWaitMs: UInt32 = 3000

    var portFrees: @Sendable (UInt16) -> Bool = { OrreryFFI.portFrees(port: $0, waitMs: FirstRun.portWaitMs) }
    var backup: @Sendable (String) -> FirstBackupDto = { OrreryFFI.firstBackup(dataDir: $0, stamp: FirstRun.stamp()) }

    static func stamp(_ now: Date = Date()) -> String { String(UInt64(max(0, now.timeIntervalSince1970) * 1000)) }

    func check(dataDir: String, port: UInt16?) -> Stop? {
        if let port, port != 0, !portFrees(port) { return .portInUse(port) }
        switch backup(dataDir) {
        case .already: return nil
        case .done(let files, let bytes):
            CoreLog.line("info", "first start backup: \(files) files, \(bytes) bytes")
            return nil
        case .diskFull: return .diskFull(dataDir)
        case .failed(let reason): return .backupFailed(reason: reason, dir: dataDir)
        }
    }

    static func needsLegacy(dataDir: String, defaults: UserDefaults) -> Bool {
        LegacySeed.pending(defaults) || !OrreryFFI.legacyImported(dataDir: dataDir)
    }

    static func legacy(dataDir: String, port: UInt16, store: LegacyWebStore) -> Legacy {
        let found: LegacyWebStore.Found = OrreryFFI.legacyImported(dataDir: dataDir) ? .nothing : store.read(port: port)
        let web: [String: String]? = switch found {
        case .values(let v): v
        case .nothing: [:]
        case .unreadable: nil
        }
        return switch OrreryFFI.legacyValues(dataDir: dataDir, web: web) {
        case .values(let values): Legacy(values: values, readable: true)
        case .nothing: Legacy(values: nil, readable: true)
        case .unreadable: Legacy(values: nil, readable: false)
        }
    }

    static func seed(_ legacy: Legacy, defaults: UserDefaults) {
        guard LegacySeed.pending(defaults) else { return }
        if let values = legacy.values {
            LegacySeed.apply(values, to: defaults)
        } else if legacy.readable {
            LegacySeed.finish(defaults)
        }
    }

    static func message(_ stop: Stop) -> String {
        switch stop {
        case .portInUse(let port): HostL10n.t("host.error.portInUse", ["port": String(port)])
        case .diskFull(let dir): L.f("firstRun.diskFull", dir)
        case .backupFailed(let reason, let dir): L.f("firstRun.backupFailed", reason, dir)
        }
    }

    @MainActor
    static func stopApp(_ message: String) -> Never {
        let alert = NSAlert()
        alert.alertStyle = .critical
        alert.messageText = "Orrery"
        alert.informativeText = message
        alert.runModal()
        exit(1)
    }
}
