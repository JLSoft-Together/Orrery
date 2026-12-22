import Foundation
import OrreryBridge

extension FilesModel {
    public var canEditTree: Bool { desk != nil }

    private var targetFolder: String {
        let at = lastFolder ?? openPath.map(EntryRules.parent)
        guard let at, EntryRules.within(at, root) else { return root }
        return at
    }

    private func dirtyWithin(_ path: String) -> Bool {
        desk?.dirtyWithin(path) ?? false
    }

    private func begin(_ op: EntryOp, name: String, error: String? = nil) {
        entryToken += 1
        entry = EntryState(op: op, name: name, error: error, busy: entry.busy)
    }

    public func startNew(directory: Bool, parent: String? = nil) {
        guard canEditTree else { return }
        begin(.new(parent: parent ?? targetFolder, directory: directory), name: "")
    }

    public func startRename(_ path: String, directory: Bool) {
        guard canEditTree, path != root else { return }
        begin(.rename(path: path, directory: directory), name: (path as NSString).lastPathComponent, error: dirtyWithin(path) ? EntryRules.dirtyKey : nil)
    }

    public func startTrash(_ path: String, directory: Bool) {
        guard canEditTree, path != root else { return }
        entryToken += 1
        entry = EntryState(error: dirtyWithin(path) ? EntryRules.dirtyKey : nil, trash: TrashAsk(path: path, directory: directory), busy: entry.busy)
    }

    public func cancelEntry() {
        entryToken += 1
        entry = EntryState(busy: entry.busy)
    }

    public func typeEntry(_ name: String) {
        guard entry.op != nil, name != entry.name else { return }
        entry.name = name
        if !entry.locked { entry.error = nil }
    }

    public func commitEntry() async {
        guard let desk, let op = entry.op, !entry.busy, !entry.locked else { return }
        if case .rename(let path, _) = op, dirtyWithin(path) {
            entry.error = EntryRules.dirtyKey
            return
        }
        let name = entry.name
        let channel: String
        var args: [String: JSONValue] = ["root": .string(root), "name": .string(name)]
        switch op {
        case .new(let parent, let directory):
            channel = "ccm:create-entry"
            args["parent"] = .string(parent)
            args["kind"] = .string(directory ? "directory" : "file")
        case .rename(let path, _):
            channel = "ccm:rename-entry"
            args["path"] = .string(path)
        }
        entry.busy = true
        let mine = entryToken
        let outcome = EntryRules.outcome(await desk.hub.call(channel, [.object(args)]))
        guard !closed else { return }
        entry.busy = false
        let current = mine == entryToken
        guard case .done = outcome else {
            if current, case .failed(let key) = outcome { entry.error = key }
            return
        }
        if current { entry = EntryState() }
        switch op {
        case .new(let parent, let directory):
            await created(parent: parent, name: name, directory: directory, open: current)
        case .rename(let path, _):
            await desk.renamed(path, to: (EntryRules.parent(path) as NSString).appendingPathComponent(name))
        }
    }

    public func confirmTrash() async {
        guard let desk, let ask = entry.trash, !entry.busy, !entry.locked else { return }
        if dirtyWithin(ask.path) {
            entry.error = EntryRules.dirtyKey
            return
        }
        entry.busy = true
        let mine = entryToken
        let outcome = EntryRules.outcome(await desk.hub.call("ccm:trash-entry", [.object(["root": .string(root), "path": .string(ask.path)])]))
        guard !closed else { return }
        entry.busy = false
        switch outcome {
        case .done:
            if mine == entryToken { entry = EntryState() }
            await desk.removed(ask.path)
        case .failed(let key):
            if mine == entryToken { entry.error = key }
        }
    }

    private func created(parent: String, name: String, directory: Bool, open: Bool) async {
        let path = (parent as NSString).appendingPathComponent(name)
        if parent != root { tree.expanded.insert(parent) }
        await desk?.changed(parent)
        if tree.children[parent] == nil { await relist(parent) }
        lastFolder = directory ? path : parent
        if !directory, open { await self.open(path) }
    }

    func relist(_ dir: String) async {
        let next = (try? await source.list(dir)) ?? []
        tree.children[dir] = next
        if dir == root { rootPhase = next.isEmpty ? .empty : .ready }
        rows = tree.rows()
    }

    func folderChanged(_ dir: String) async {
        if tree.children[dir] != nil { await relist(dir) }
    }

    func entryRenamed(_ from: String, to: String) async {
        tree.expanded = Set(tree.expanded.map { EntryRules.moved($0, from: from, to: to) })
        for key in tree.children.keys where EntryRules.within(key, from) { tree.children[key] = nil }
        if let at = lastFolder { lastFolder = EntryRules.moved(at, from: from, to: to) }
        await folderChanged(EntryRules.parent(from))
        for dir in tree.expanded where EntryRules.within(dir, to) { await relist(dir) }
        rows = tree.rows()
        guard let open = openPath, EntryRules.within(open, from) else { return }
        if let edit, edit.isDirty {
            let moved = EntryRules.moved(open, from: from, to: to)
            edit.path = moved
            openPath = moved
            edit.armDraft()
            watchOpenFile()
            return
        }
        edit?.detach()
        dropEdit()
        if open == from { await load(to) } else { closeDocument() }
    }

    func entryRemoved(_ path: String) async {
        tree.expanded = tree.expanded.filter { !EntryRules.within($0, path) }
        for key in tree.children.keys where EntryRules.within(key, path) { tree.children[key] = nil }
        if let at = lastFolder, EntryRules.within(at, path) { lastFolder = nil }
        await folderChanged(EntryRules.parent(path))
        rows = tree.rows()
        guard let open = openPath, EntryRules.within(open, path) else { return }
        if let edit, edit.isDirty {
            edit.note = .gone
            return
        }
        edit?.detach()
        dropEdit()
        closeDocument()
    }
}
