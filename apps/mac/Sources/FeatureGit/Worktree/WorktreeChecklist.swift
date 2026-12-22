import SwiftUI
import OrreryBridge
import OrreryUI

public struct ChecklistItem: Sendable, Equatable, Identifiable {
    public var id: String
    public var text: String
    public var done: Bool
}

public struct WorktreeChecklist: Sendable, Equatable {
    public var items: [ChecklistItem]
    public var script: String
    public var state: String
    public var stale: Bool
    public var head: String = ""

    public var open: Int { items.filter { !$0.done }.count }
    public var checkBad: Bool { !script.isEmpty && (state == "fail" || (state == "pass" && stale)) }

    static func parse(_ v: JSONValue) -> WorktreeChecklist {
        let checked = v["check"]?["head"]?.string ?? ""
        let head = v["head"]?.string ?? ""
        return WorktreeChecklist(
            items: v["items"]?.array?.compactMap { i in
                i["id"]?.string.map { ChecklistItem(id: $0, text: i["text"]?.string ?? "", done: i["done"]?.bool ?? false) }
            } ?? [],
            script: v["check"]?["script"]?.string ?? "", state: v["check"]?["state"]?.string ?? "idle",
            stale: !checked.isEmpty && checked != head, head: head
        )
    }
}

extension WorktreeModel {
    func checklist(_ row: WorktreeRow, _ extra: [String: JSONValue]) async -> Result<JSONValue, CoreOpError> {
        var req: [String: JSONValue] = ["dir": .string(row.root), "wt": .string(row.path)]
        req.merge(extra) { _, new in new }
        return await request("ccm:checklist", req, ask: false)
    }

    func loadChecklists(_ rows: [WorktreeRow], mine: Int) async {
        var next: [String: WorktreeChecklist] = [:]
        for row in rows where canMerge(row) {
            let reply = await checklist(row, ["op": .string("list")])
            guard mine == scanSeq else { return }
            if case .success(let v) = reply { next[row.path] = WorktreeChecklist.parse(v) }
        }
        checklists = next
    }

    public func toggleChecklist(_ row: WorktreeRow) {
        Task { await flushRemovals() }
        checklistDraft = ""
        checklistOpen = checklistOpen == row.path ? nil : row.path
    }

    func edit(_ row: WorktreeRow, _ extra: [String: JSONValue]) async -> Bool {
        let mine = seq
        let reply = await checklist(row, extra)
        guard mine == seq else { return false }
        switch reply {
        case .success(let v):
            checklists[row.path] = WorktreeChecklist.parse(v)
            return true
        case .failure(let e):
            note = GitNote(text: errorText(e), error: true)
            return false
        }
    }

    public func setDone(_ row: WorktreeRow, _ item: ChecklistItem) async {
        _ = await edit(row, ["op": .string("toggle"), "id": .string(item.id), "done": .bool(!item.done)])
    }

    public func addItem(_ row: WorktreeRow) async {
        let text = checklistDraft.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty else { return }
        if await edit(row, ["op": .string("add"), "text": .string(text)]), checklistOpen == row.path { checklistDraft = "" }
    }

    public func removeItem(_ row: WorktreeRow, _ item: ChecklistItem) {
        let key = ChecklistRemoval.key(row, item)
        guard removals[key] == nil else { return }
        removals[key] = ChecklistRemoval(row: row, item: item)
        let delay = undoDelay
        removalTimers[key] = Task { [weak self] in
            try? await Task.sleep(for: delay)
            guard !Task.isCancelled else { return }
            await self?.commitRemoval(key)
        }
    }

    public func undoRemove(_ row: WorktreeRow, _ item: ChecklistItem) {
        let key = ChecklistRemoval.key(row, item)
        guard removals[key]?.sent == false else { return }
        removalTimers.removeValue(forKey: key)?.cancel()
        removals[key] = nil
    }

    func commitRemoval(_ key: String) async {
        guard let pending = removals[key], !pending.sent else { return }
        removalTimers.removeValue(forKey: key)?.cancel()
        removals[key]?.sent = true
        _ = await edit(pending.row, ["op": .string("remove"), "id": .string(pending.item.id)])
        removals[key] = nil
    }

    public func flushRemovals() async {
        for key in removals.keys.sorted() { await commitRemoval(key) }
    }
}

public struct ChecklistRemoval: Sendable, Equatable {
    public var row: WorktreeRow
    public var item: ChecklistItem
    public var sent = false

    static func key(_ row: WorktreeRow, _ item: ChecklistItem) -> String { row.path + "\u{1}" + item.id }
}

struct WorktreeChecklistView: View {
    @Bindable var model: WorktreeModel
    let row: WorktreeRow

    var body: some View {
        let list = model.checklists[row.path]
        let items = (list?.items ?? []).filter { model.removals[ChecklistRemoval.key(row, $0)] == nil }
        let open = items.filter { !$0.done }.count
        VStack(alignment: .leading, spacing: Space.xs) {
            HStack(spacing: Space.sm) {
                KitButton(L.f("m12.wt.check.title", items.count - open, items.count), icon: .tasks, variant: .ghost, id: "m12.wt.check.\(row.name)") { model.toggleChecklist(row) }
                if open > 0 { RemoteStatusLabel(status: .waiting, text: L.f("m12.wt.check.open", open)) }
                if let list, list.checkBad { RemoteStatusLabel(status: .error, text: L.s(list.stale ? "m12.wt.check.stale" : "m12.wt.check.failed")) }
                Spacer(minLength: 0)
            }
            if model.checklistOpen == row.path {
                ForEach(list?.items ?? []) { item in line(item) }
                script(list)
                HStack(spacing: Space.sm) {
                    KitTextField(L.s("m12.wt.check.hint"), text: $model.checklistDraft, icon: .plus, id: "m12.wt.check.add") { Task { await model.addItem(row) } }
                    KitButton(L.s("m12.wt.check.add")) { Task { await model.addItem(row) } }
                }
            }
        }
    }

    @ViewBuilder private func script(_ list: WorktreeChecklist?) -> some View {
        let text = list?.script ?? ""
        let running = model.checking.contains(row.path)
        if model.scriptEditing == row.path {
            HStack(spacing: Space.sm) {
                KitTextField(L.s("n2.wt.check.scriptHint"), text: $model.scriptDraft, icon: .run, id: "n2.wt.check.script") { Task { await model.saveScript(row) } }
                KitButton(L.s("action.cancel"), variant: .ghost) { model.cancelScript() }
                KitButton(L.s("n2.wt.check.save"), id: "n2.wt.check.save.\(row.name)") { Task { await model.saveScript(row) } }
            }
        } else if text.isEmpty {
            KitButton(L.s("n2.wt.check.addScript"), icon: .plus, variant: .ghost, id: "n2.wt.check.addScript.\(row.name)") { model.editScript(row) }
        } else {
            let runnable = WorktreeScript.runnable([text])
            WorktreeCommands(commands: [text])
            if !runnable { InlineNote(L.s("m12.wt.cmd.hidden"), tone: .status(.error), icon: .error) }
            HStack(spacing: Space.sm) {
                if running {
                    RemoteStatusLabel(status: .working, text: L.s("n2.wt.check.running"))
                } else if list?.state == "pass", list?.stale == false {
                    RemoteStatusLabel(status: .done, text: L.s("n2.wt.check.passed"))
                }
                Spacer(minLength: 0)
                KitButton(L.s("n2.wt.check.edit"), variant: .ghost, disabled: running) { model.editScript(row) }
                KitButton(L.s("n2.wt.check.run"), icon: .run, disabled: running || !runnable || model.runCheck == nil, id: "n2.wt.check.run.\(row.name)") { Task { await model.runScript(row) } }
            }
        }
    }

    @ViewBuilder private func line(_ item: ChecklistItem) -> some View {
        if let pending = model.removals[ChecklistRemoval.key(row, item)] {
            if !pending.sent {
                HStack(spacing: Space.sm) {
                    KitIcon(.trash, size: .sm, tone: .tertiary)
                    KitText(L.f("m14.wt.check.removed", item.text), .small, tone: .tertiary, lines: 2)
                        .frame(maxWidth: .infinity, alignment: .leading)
                    KitButton(L.s("m14.wt.check.restore"), variant: .ghost, id: "m14.wt.check.restore.\(item.id)") { model.undoRemove(row, item) }
                }
            }
        } else {
            HStack(spacing: Space.sm) {
                IconButton(item.done ? .done : .idle, label: L.f(item.done ? "m12.wt.check.undo" : "m12.wt.check.done", item.text), size: .xs) { Task { await model.setDone(row, item) } }
                KitText(item.text, .small, tone: item.done ? .tertiary : .secondary, lines: 3)
                    .frame(maxWidth: .infinity, alignment: .leading)
                IconButton(.close, label: L.f("m12.wt.check.remove", item.text), size: .xs) { model.removeItem(row, item) }
            }
        }
    }
}
