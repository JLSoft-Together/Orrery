import AppKit
import Foundation
import OrreryBridge
import OrreryUI

public enum LogDiffPhase: Sendable, Equatable {
    case idle, loading, ready, binary, tooLarge, empty, error
}

public struct LogFileNode: KitOutlineItem, Equatable {
    public var id: String
    public var name: String
    public var file: GitCommitFile?
    public var count: Int
    public var children: [LogFileNode]?
}

public enum LogFileTree {
    public static func build(_ files: [GitCommitFile]) -> [LogFileNode] {
        final class Dir {
            var dirs: [String: Dir] = [:]
            var files: [GitCommitFile] = []
            var count = 0
        }
        let root = Dir()
        for f in files {
            var d = root
            let parts = f.path.split(separator: "/").map(String.init)
            for p in parts.dropLast() {
                if d.dirs[p] == nil { d.dirs[p] = Dir() }
                d = d.dirs[p]!
                d.count += 1
            }
            d.files.append(f)
        }
        func nodes(_ d: Dir, prefix: String) -> [LogFileNode] {
            let dirs = d.dirs.keys.sorted { $0.localizedStandardCompare($1) == .orderedAscending }.map { name -> LogFileNode in
                let child = d.dirs[name]!
                let path = prefix + name
                return LogFileNode(id: "d:" + path, name: name, file: nil, count: child.count, children: nodes(child, prefix: path + "/"))
            }
            let leaves = d.files.sorted { $0.path.localizedStandardCompare($1.path) == .orderedAscending }.map {
                LogFileNode(id: "f:" + $0.path, name: ($0.path as NSString).lastPathComponent, file: $0, count: 0, children: nil)
            }
            return dirs + leaves
        }
        return nodes(root, prefix: "")
    }

    public static func dirIDs(_ nodes: [LogFileNode]) -> [String] {
        nodes.flatMap { n in n.children.map { [n.id] + dirIDs($0) } ?? [] }
    }

    public static func fileCount(_ node: LogFileNode) -> Int {
        guard let kids = node.children else { return 1 }
        return kids.reduce(0) { $0 + fileCount($1) }
    }
}

extension GitLogModel {
    public var tree: [LogFileNode] { LogFileTree.build(files) }
    public var blockCount: Int { diffLayout == .split ? diffSplit.blocks.count : diffInline.blocks.count }
    public var language: SyntaxLanguage? { shown.flatMap { SyntaxLanguage.detect(path: $0.path) } }

    func syncDetail() {
        guard let d = detail, d.hash == snap.selected else { return }
        let list = d.files ?? []
        let keep = list.first { $0.path == wantPath } ?? list.first { wantPath != nil && $0.origPath == wantPath }
        if pendingFull {
            pendingFull = false
            diffFull = true
        }
        if previewOpen || diffFull {
            let f = keep ?? list.first
            shown = f
            selectedPath = f?.path
        } else {
            selectedPath = keep?.path
        }
        loadDiffIfNeeded()
    }

    func loadDiffIfNeeded() {
        guard diffOpen, let hash = snap.selected, let file = shown else { return }
        let key = [hash, file.path, file.origPath ?? ""].joined(separator: "\u{1}")
        guard key != loadedKey else { return }
        loadedKey = key
        diffToken += 1
        let mine = diffToken
        diffPhase = .loading
        currentBlock = 0
        diffExpanded = []
        logPicture = nil
        let root = snap.root ?? repo
        if PictureRules.applies(file.path) {
            diffText = ""
            diffInline = .empty
            diffSplit = .empty
            diffItems = []
            loadPicture(root: root, hash: hash, file: file, token: diffToken)
            return
        }
        Task { [weak self] in
            let res = await Task.detached(priority: .userInitiated) { GitLogEngine.diff(root: root, hash: hash, file: file) }.value
            guard let self, mine == self.diffToken else { return }
            switch res {
            case .error: self.diffPhase = .error
            case .binary: self.diffPhase = .binary
            case .tooLarge: self.diffPhase = .tooLarge
            case .text(let text):
                self.diffText = DiffMask.patch(text, self.mask)
                await self.recomputeDiff(token: mine)
            }
        }
    }

    func recomputeDiff(token mine: Int) async {
        let text = diffText
        let open = diffExpanded
        let options = DiffOptions()
        if diffLayout == .split {
            let next = await Task.detached(priority: .userInitiated) { DiffCore.split(text, options: options, expanded: open) }.value
            guard mine == diffToken else { return }
            diffSplit = next
            diffPhase = next.left.isEmpty && next.right.isEmpty ? .empty : .ready
            return
        }
        let next = await Task.detached(priority: .userInitiated) { DiffCore.inline(text, options: options, expanded: open) }.value
        guard mine == diffToken else { return }
        diffInline = next
        diffItems = DiffItemsBuilder.build(next, rows: [], rowIDs: [:], hunkBars: false)
        diffPhase = next.items.isEmpty ? .empty : .ready
    }

    public func expandDiff(_ key: String) {
        diffExpanded.insert(key)
        let mine = diffToken
        Task { await recomputeDiff(token: mine) }
    }

    public func setDiffLayout(_ next: DiffLayoutMode) {
        guard next != diffLayout else { return }
        diffLayout = next
        defaults.set(next.rawValue, forKey: Keys.layout)
        popupBlock = nil
        guard !diffText.isEmpty else { return }
        let mine = diffToken
        Task { await recomputeDiff(token: mine) }
    }

    public func stepBlock(_ delta: Int) {
        let n = blockCount
        guard n > 0 else { return }
        currentBlock = ((currentBlock + delta) % n + n) % n
    }

    public func focusBlock(_ index: Int) {
        guard (0..<blockCount).contains(index) else { return }
        currentBlock = index
    }

    public func popupInfo(_ block: Int) -> HunkPopupInfo? {
        guard diffSplit.blocks.indices.contains(block) else { return nil }
        let b = diffSplit.blocks[block]
        let old = diffSplit.left.filter { $0.block == block && $0.kind == .removed }
        return HunkPopupInfo(index: block, total: diffSplit.blocks.count, kind: b.kind, old: old, added: b.adds)
    }

    public func openFile(_ file: GitCommitFile, full: Bool = false) {
        guard snap.selected != nil else { return }
        wantPath = file.path
        selectedPath = file.path
        if full { diffFull = true }
        if previewOpen || diffFull { shown = file }
        loadDiffIfNeeded()
    }

    public func pickFile(_ path: String) {
        guard let f = files.first(where: { $0.path == path }) else { return }
        openFile(f)
    }

    public func stepFile(_ delta: Int) {
        let list = files
        guard !list.isEmpty else { return }
        let at = list.firstIndex { $0.path == shown?.path } ?? 0
        openFile(list[min(max(at + delta, 0), list.count - 1)])
    }

    public func stepCommit(_ delta: Int) {
        guard let at = selectedIndex, rows.indices.contains(at + delta) else { return }
        select(rows[at + delta].hash)
    }

    public func closeFull() {
        diffFull = false
        if !previewOpen { shown = nil }
    }

    public func togglePreview() {
        previewOpen.toggle()
        if previewOpen { syncDetail() } else if !diffFull { shown = nil }
    }

    public func openCommit(_ hash: String) {
        pendingFull = true
        if hash == snap.selected { syncDetail() } else { select(hash) }
    }

    public func findBranches() {
        guard case .idle = branches, let hash = snap.selected else { return }
        branches = .loading
        branchToken += 1
        let mine = branchToken
        let root = snap.root ?? repo
        Task { [weak self] in
            let res = await Task.detached { GitLogEngine.contains(root: root, hash: hash) }.value
            guard let self, mine == self.branchToken, self.snap.selected == hash else { return }
            self.branches = res.map { .found($0) } ?? .failed
        }
    }

    public func copy(_ text: String, label: String? = nil) {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(text, forType: .string)
        copied = label ?? String(text.prefix(8))
        let shownLabel = copied
        Task { [weak self] in
            try? await Task.sleep(for: .milliseconds(1500))
            if self?.copied == shownLabel { self?.copied = nil }
        }
    }

    public func commitMenu(_ hash: String) -> [KitMenuAction] {
        let subject = rows.first { $0.hash == hash }?.subject ?? ""
        return [
            KitMenuAction(L.s("log.menu.copyHash")) { [weak self] in self?.copy(hash) },
            KitMenuAction(L.s("log.menu.copyMessage")) { [weak self] in
                guard let self else { return }
                let full = self.detail?.hash == hash ? self.detail?.message : nil
                self.copy(full ?? subject, label: String(hash.prefix(8)))
            },
            KitMenuAction(L.s("log.menu.showDiff")) { [weak self] in self?.openCommit(hash) }
        ]
    }

    public func fileMenu(_ file: GitCommitFile) -> [KitMenuAction] {
        var out = [KitMenuAction(L.s("log.menu.showDiff")) { [weak self] in self?.openFile(file, full: true) }]
        if file.kind != "deleted", let open = openCurrent {
            let abs = (snap.root ?? repo) + "/" + file.path
            out.append(KitMenuAction(L.s("log.menu.openCurrent")) { open(abs) })
        }
        out.append(KitMenuAction(L.s("log.menu.copyPath")) { [weak self] in self?.copy(file.path, label: file.path) })
        return out
    }
}
