import Foundation
import OrreryBridge
import OrreryUI

struct ToolNote: Equatable {
    var text: String
    var error: Bool
}

struct PrefEditState: Equatable {
    var key: String?
    var type = ""
    var before: JSONValue = .null
    var text = ""
    var pendingWrite = false
    var pendingRestore = false
}

enum PrefRule {
    static let types: Set<String> = ["string", "int", "long", "float", "boolean", "set"]
    static let stringMax = 100_000
    static let setMax = 1000

    static func isInteger(_ s: String) -> Bool {
        guard !s.isEmpty, s.count <= 20 else { return false }
        let digits = s.hasPrefix("-") ? s.dropFirst() : Substring(s)
        return !digits.isEmpty && digits.count <= 19 && digits.allSatisfy { $0.isASCII && $0.isNumber }
    }

    static func after(type: String, text: String) -> JSONValue? {
        switch type {
        case "string": return text.count <= stringMax ? .string(text) : nil
        case "set":
            let lines = text.split(separator: "\n", omittingEmptySubsequences: false).map(String.init)
            let items = lines.count == 1 && lines[0].isEmpty ? [] : lines
            return items.count <= setMax ? .array(items.map { .string($0) }) : nil
        case "boolean":
            let t = text.trimmingCharacters(in: .whitespaces)
            return t == "true" || t == "false" ? .string(t) : nil
        case "int":
            let t = text.trimmingCharacters(in: .whitespaces)
            guard isInteger(t), let n = Int64(t), (-2_147_483_648...2_147_483_647).contains(n) else { return nil }
            return .string(String(n))
        case "long":
            let t = text.trimmingCharacters(in: .whitespaces)
            guard isInteger(t), let n = Int64(t) else { return nil }
            return .string(String(n))
        case "float":
            let t = text.trimmingCharacters(in: .whitespaces)
            guard !t.isEmpty, let f = Double(t), f.isFinite else { return nil }
            return .string(t)
        default: return nil
        }
    }

    static func editText(_ e: PrefEntry) -> String {
        if e.type == "set" { return (e.raw.array ?? []).compactMap(\.string).joined(separator: "\n") }
        return e.value
    }
}

extension DeviceAppDataModel {
    var listedPkg: String? { state.value?.pkg }
    var editing: String? { edit.key }

    func beginEdit(_ e: PrefEntry) {
        guard !e.sensitive, PrefRule.types.contains(e.type), !working else { return }
        edit = PrefEditState(key: e.key, type: e.type, before: e.raw, text: PrefRule.editText(e))
        actionNote = nil
    }

    func cancelEdit() {
        edit = PrefEditState()
    }

    var editAfter: JSONValue? {
        guard edit.key != nil else { return nil }
        return PrefRule.after(type: edit.type, text: edit.text)
    }

    var editChanged: Bool { editAfter.map { $0 != edit.before } ?? false }

    func requestWrite() {
        guard editAfter != nil, editChanged, !working, listedPkg != nil else { return }
        edit.pendingWrite = true
    }

    func requestRestore() {
        guard !working, listedPkg != nil else { return }
        edit.pendingRestore = true
    }

    func dismissConfirm() {
        edit.pendingWrite = false
        edit.pendingRestore = false
    }

    func confirmWrite() async {
        guard let key = edit.key, let after = editAfter, let pkg = listedPkg, let name = openName else { return }
        edit.pendingWrite = false
        let entry: JSONValue = .object(["key": .string(key), "type": .string(edit.type), "before": edit.before, "after": after])
        await prefsCall("ccm:appdata-prefs-write", [.string(id), .string(pkg), .string(name), entry], name: name)
    }

    func confirmRestore() async {
        guard let pkg = listedPkg, let name = openName else { return }
        edit.pendingRestore = false
        await prefsCall("ccm:appdata-prefs-restore", [.string(id), .string(pkg), .string(name)], name: name)
    }

    private func prefsCall(_ channel: String, _ args: [JSONValue], name: String) async {
        guard !working else { return }
        working = true
        actionNote = nil
        let g = detailGen
        let raw = await hub.call(channel, args)
        working = false
        guard g == detailGen, openName == name else { return }
        if DeviceToolText.isCancelled(raw) { return }
        switch DeviceToolCall.outcome(raw) {
        case .failure(let f): actionNote = ToolNote(text: f.text, error: true)
        case .success(let v):
            detail = .ready(AppDataDetail(name: name, kind: .prefs(Self.prefs(v), hasOriginal: v.flag("hasOriginal"))))
            edit = PrefEditState()
            actionNote = ToolNote(text: L.s(channel.hasSuffix("write") ? "devtools.data.prefs.written" : "devtools.data.prefs.restored"), error: false)
        }
    }

    func confirmClear() async {
        pendingClear = false
        guard let pkg = listedPkg, !working else { return }
        working = true
        actionNote = nil
        let raw = await hub.call("ccm:dev-clear-data", [.string(id), .string(pkg)])
        working = false
        if DeviceToolText.isCancelled(raw) { return }
        switch DeviceToolCall.outcome(raw) {
        case .failure(let f): actionNote = ToolNote(text: f.text, error: true)
        case .success:
            await load()
            actionNote = ToolNote(text: L.f("devtools.data.clear.done", pkg), error: false)
        }
    }
}
