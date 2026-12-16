import Foundation
import OrreryBridge

public enum StageMode: String, Sendable, Equatable {
    case stage, grid

    public static let modeKey = "ccm.ws.layoutMode"
    public static let countKey = "ccm.ws.stageCount"

    init(_ raw: String) { self = raw == "grid" ? .grid : .stage }
}

public enum StageSeg: String, Sendable, Equatable, CaseIterable {
    case one = "1", two = "2", grid
}

public struct LayoutUndoState: Sendable, Equatable {
    public var before: WsTree
    public var labelKey: String
    public var token: Int
}

extension WorkspaceModel {
    public static let undoSeconds: Double = 5

    public var recentGroupIds: [String] {
        var seen: [String] = []
        for tabId in mru {
            if let g = layout.groups.first(where: { $0.tabs.contains { $0.id == tabId } }), !seen.contains(g.id) { seen.append(g.id) }
        }
        return seen
    }

    public var shownGroupIds: [String] {
        let ids = layout.groups.map(\.id)
        guard stageMode == .stage, ids.count > 1 else { return ids }
        return WsStage.keys(stagePair, count: stageCount, active: layout.focusedGroup?.id, keys: ids, recent: recentGroupIds)
    }

    public var seg: StageSeg {
        StageSeg(rawValue: WsStage.seg(mode: stageMode.rawValue, shown: stageMode == .stage ? min(stageCount, layout.groups.count) : 0)) ?? .grid
    }

    public func setSeg(_ seg: StageSeg) {
        switch seg {
        case .grid:
            stageMode = .grid
        case .one:
            stageMode = .stage
            stageCount = 1
        case .two:
            guard layout.groups.count > 1 else { return }
            stageMode = .stage
            stageCount = 2
            fillRight()
        }
        defaults.set(stageMode.rawValue, forKey: StageMode.modeKey)
        defaults.set(String(stageCount), forKey: StageMode.countKey)
    }

    func fillRight() {
        let ids = layout.groups.map(\.id)
        let focus = layout.focusedGroup?.id
        if let r = stagePair.right, ids.contains(r), r != focus { return }
        let pick = recentGroupIds.first { $0 != focus && ids.contains($0) } ?? ids.first { $0 != focus }
        stagePair = WsPair(left: focus, right: pick)
    }

    public func openBeside(group id: String) {
        let pair = WsStage.openBeside(stagePair, key: id, active: layout.focusedGroup?.id)
        stagePair = pair
        if stageMode == .stage, stageCount != 2, layout.groups.count > 1 { setSeg(.two) }
    }

    public var canUndoLayout: Bool {
        guard let u = undo else { return false }
        return Set(u.before.leaves) == Set(layout.groups.map(\.id))
    }

    @discardableResult
    public func mutateTree(_ labelKey: String, _ body: (inout WorkspaceLayout) -> Bool) -> Bool {
        guard let before = layout.tree else { return false }
        var next = layout
        guard body(&next), next.tree != before else { return false }
        layout = next
        armUndo(before: before, labelKey: labelKey)
        return true
    }

    func armUndo(before: WsTree, labelKey: String) {
        let token = (undo?.token ?? 0) + 1
        undo = LayoutUndoState(before: before, labelKey: labelKey, token: token)
        undoTask?.cancel()
        undoTask = Task { [weak self] in
            try? await Task.sleep(for: .seconds(Self.undoSeconds))
            guard !Task.isCancelled else { return }
            self?.expireUndo(token)
        }
    }

    func expireUndo(_ token: Int) {
        if undo?.token == token { undo = nil }
    }

    public func undoLayout() {
        guard canUndoLayout, let u = undo else {
            undo = nil
            return
        }
        undoTask?.cancel()
        layout.restoreTree(u.before)
        undo = nil
    }

    public func applyPreset(_ preset: WsPreset) {
        if preset == .one {
            setSeg(.one)
            return
        }
        setSeg(.grid)
        mutateTree("ws.undo.preset") { $0.applyPreset(preset) }
    }

    public func evenLayout() {
        setSeg(.grid)
        mutateTree("ws.undo.even") { l in
            l.equalize()
            return true
        }
    }

    public func applyDrop(_ drop: WsDrop) {
        switch drop.kind {
        case "dock":
            guard let target = drop.key, let edge = drop.edge.flatMap(WsEdge.init(rawValue:)) else { return }
            mutateTree("ws.undo.moved") { $0.moveGroup(drop.sourceKey, onto: target, edge: edge) }
        case "swap":
            guard let target = drop.key else { return }
            mutateTree("ws.undo.swapped") { $0.swapGroups(drop.sourceKey, target) }
        default:
            return
        }
        layout.focus(group: drop.sourceKey)
    }

    public enum PresetBlock: Equatable, Sendable {
        case single, frames, tooSmall
    }

    public func presetBlock(canvas: CGSize) -> PresetBlock? {
        guard let t = layout.tree, layout.groups.count > 1 else { return .single }
        if !t.presetAllowed { return .frames }
        if canvas.width > 0, canvas.height > 0, !t.fits(width: canvas.width, height: canvas.height) { return .tooSmall }
        return nil
    }
}
