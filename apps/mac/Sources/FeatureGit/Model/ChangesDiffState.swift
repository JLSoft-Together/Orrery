import Foundation
import OrreryBridge
import OrreryUI

extension ChangesModel {
    public var blockCount: Int { layout == .split ? split.blocks.count : inline.blocks.count }
    public var canRevertBlocks: Bool { canApplyHunks && side == .unstaged }
    public var revertBlocked: String? { busy ? L.s("diff.revert.blocked") : nil }

    func rebuildItems() {
        items = DiffItemsBuilder.build(inline, rows: rows, rowIDs: rowIDs, hunkBars: canApplyHunks)
    }

    public func expand(_ key: String) async {
        guard !unified.isEmpty else { return }
        expanded.insert(key)
        await recompute()
    }

    public func setOptions(_ next: DiffOptions) async {
        guard next != diffOptions else { return }
        diffOptions = next
        expanded = []
        await recompute()
    }

    public func setLayout(_ next: DiffLayoutMode) async {
        guard next != layout else { return }
        layout = next
        popupBlock = nil
        await recompute()
    }

    public func pickLayout(_ next: DiffLayoutMode) {
        Task { await setLayout(next) }
    }

    func recompute() async {
        let text = unified
        let options = diffOptions
        let open = expanded
        let mode = layout
        token += 1
        let mine = token
        if mode == .split {
            let next = await Task.detached(priority: .userInitiated) { DiffCore.split(text, options: options, expanded: open) }.value
            guard mine == token else { return }
            split = next
            currentBlock = min(currentBlock, max(next.blocks.count - 1, 0))
            return
        }
        let next = await Task.detached(priority: .userInitiated) { DiffCore.inline(text, options: options, expanded: open) }.value
        guard mine == token else { return }
        inline = next
        currentBlock = min(currentBlock, max(next.blocks.count - 1, 0))
        rebuildItems()
    }

    public func popupInfo(_ block: Int) -> HunkPopupInfo? {
        guard split.blocks.indices.contains(block) else { return nil }
        let b = split.blocks[block]
        let old = split.left.filter { $0.block == block && $0.kind == .removed }
        return HunkPopupInfo(index: block, total: split.blocks.count, kind: b.kind, old: old, added: b.adds)
    }

    public func focusBlock(_ index: Int) {
        guard (0..<blockCount).contains(index) else { return }
        currentBlock = index
    }

    public func stepBlock(_ delta: Int) {
        let n = blockCount
        guard n > 0 else { return }
        currentBlock = ((currentBlock + delta) % n + n) % n
        if popupBlock != nil { popupBlock = currentBlock }
    }

    public func requestRevert(block: Int) {
        guard canRevertBlocks, !busy, let path = selected, let text = DiffCore.blockPatch(unified, highlight: diffOptions.highlight, block: block, context: diffOptions.context) else { return }
        currentBlock = block
        confirm = .revertBlock(path: path, block: block, preview: DiffPatch.parse(text).preview(hunk: 0))
    }

    func applyRevert(path: String, block: Int) async {
        guard path == selected, let text = DiffCore.blockPatch(unified, highlight: diffOptions.highlight, block: block, context: diffOptions.context) else { return }
        await write { try await self.git.apply(repo: self.repo, patch: text, action: .discard) }
    }
}
