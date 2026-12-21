import Foundation
import OrreryBridge
import OrreryUI

enum BackupKind: Equatable {
    case export
    case restore
}

struct BackupState: Equatable {
    var running: BackupKind?
    var started = Date()
    var retry: BackupKind?
}

extension DeviceAppDataModel {
    var backupBusy: Bool { backup.running != nil }

    func retryBackup(device: String) async {
        guard let kind = backup.retry, !working else { return }
        switch kind {
        case .export: await runExport()
        case .restore: await importData(device: device)
        }
    }

    func runExport() async {
        guard let pkg = listedPkg, !working else { return }
        let raw = await backupCall(.export, "ccm:appdata-export", [.string(id), .string(pkg)])
        guard let raw, case .success(let v) = DeviceToolCall.outcome(raw) else { return }
        let skipped = ToolInt.count(v.num("skipped"))
        var text = L.f("devtools.data.export.done", v.text("name"), ToolFormat.bytes(v.num("bytes")), v.text("inDir"))
        if skipped > 0 { text += " " + L.f("devtools.data.export.skipped", skipped) }
        actionNote = ToolNote(text: text, error: false)
    }

    func importData(device: String) async {
        guard let pkg = listedPkg, !working else { return }
        let raw = await backupCall(.restore, "ccm:appdata-import", [.string(id), .string(pkg), .string(device)])
        guard let raw, case .success(let v) = DeviceToolCall.outcome(raw) else { return }
        let files = ToolInt.count(v.num("files"))
        await load()
        actionNote = ToolNote(text: L.f("devtools.data.import.done", pkg, files), error: false)
    }

    private func backupCall(_ kind: BackupKind, _ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError>? {
        working = true
        actionNote = nil
        backup = BackupState(running: kind, started: Date())
        let raw = await hub.call(channel, args)
        working = false
        backup.running = nil
        if DeviceToolText.isCancelled(raw) { return nil }
        if case .failure(let f) = DeviceToolCall.outcome(raw) {
            actionNote = ToolNote(text: f.text, error: true)
            backup.retry = kind
            return nil
        }
        return raw
    }
}
