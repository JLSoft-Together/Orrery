import Foundation
import OrreryBridge
import OrreryUI

public enum PaneLayoutAction: String, Sendable, CaseIterable {
    case splitRight, splitDown, focus, swap, zoom, detach, close
}

public struct PaneLayoutContext: Equatable, Sendable {
    public var multi: Bool
    public var zoomed: Bool
    public var canDetach: Bool

    public init(multi: Bool, zoomed: Bool, canDetach: Bool) {
        self.multi = multi
        self.zoomed = zoomed
        self.canDetach = canDetach
    }

    public var items: [(action: PaneLayoutAction, separatorBefore: Bool)] {
        var out: [(action: PaneLayoutAction, separatorBefore: Bool)] = [(.splitRight, false), (.splitDown, false)]
        if multi {
            out.append((.focus, true))
            out.append((.swap, false))
        }
        var sep = true
        if multi || zoomed {
            out.append((.zoom, sep))
            sep = false
        }
        if canDetach {
            out.append((.detach, sep))
            sep = false
        }
        out.append((.close, sep))
        return out
    }
}

extension WorkspaceModel {
    public static let dimKey = "ccm.workspace.dim"
    static let nextDirs: [WsDir] = [.right, .down, .left, .up]

    public var canZoom: Bool { stageMode == .grid && layout.groups.count > 1 }

    public var zoomActiveId: String? {
        guard stageMode == .grid, layout.groups.count > 1, let z = zoomedGroupId, layout.groups.contains(where: { $0.id == z }) else { return nil }
        return z
    }

    func normalizeZoom() {
        guard let z = zoomedGroupId else { return }
        if layout.groups.count < 2 || !layout.groups.contains(where: { $0.id == z }) || layout.focusedGroup?.id != z { zoomedGroupId = nil }
    }

    public func toggleZoom(group id: String? = nil) {
        guard let target = id ?? layout.focusedGroup?.id else { return }
        if zoomedGroupId == target {
            zoomedGroupId = nil
            return
        }
        guard canZoom, layout.groups.contains(where: { $0.id == target }) else { return }
        layout.focus(group: target)
        zoomedGroupId = target
    }

    public func zoomHidden(tabId: String) -> Int {
        guard let z = zoomActiveId, layout.groups.first(where: { $0.id == z })?.tabs.contains(where: { $0.id == tabId }) == true else { return 0 }
        return layout.groups.count - 1
    }

    public func isDimmed(group id: String) -> Bool {
        guard dimInactive, zoomActiveId == nil, shownGroupIds.count > 1, shownGroupIds.contains(id) else { return false }
        return id != layout.focusedGroup?.id
    }

    public func toggleDim() {
        dimInactive.toggle()
    }

    public func toggleFold(project: String) {
        layout.toggleFold(project)
    }

    public func skipSplitHint(_ signature: String) {
        splitHintSkipped = SplitHint.addSkipped(splitHintSkipped, signature)
        defaults.set(SplitHint.encode(splitHintSkipped), forKey: SplitHint.skipKey)
    }

    public func acceptSplitHint() {
        setSeg(.two)
    }

    public func nextGroup(from id: String) -> String? {
        if let t = layout.tree {
            for dir in Self.nextDirs {
                if let n = t.neighbor(of: id, dir) { return n }
            }
        }
        return layout.groups.first { $0.id != id }?.id
    }

    public func paneLayoutContext(for tab: PaneTab) -> PaneLayoutContext {
        let group = layout.groups.first { $0.tabs.contains { $0.id == tab.id } }
        return PaneLayoutContext(
            multi: stageMode == .grid && layout.groups.count > 1,
            zoomed: zoomActiveId != nil && zoomActiveId == group?.id,
            canDetach: group.map { layout.canDetach(group: $0.id) } ?? false
        )
    }

    public func runPaneLayout(_ action: PaneLayoutAction, tab: PaneTab) {
        guard let group = layout.groups.first(where: { $0.tabs.contains { $0.id == tab.id } }) else { return }
        layout.activate(tab.id)
        switch action {
        case .splitRight:
            layout.splitRight(title: L.s("ws.shellTitle"), cwd: localCwd(tab))
        case .splitDown:
            layout.splitRight(title: L.s("ws.shellTitle"), cwd: localCwd(tab), row: false)
        case .focus:
            if let next = nextGroup(from: group.id) { layout.focus(group: next) }
        case .swap:
            if let next = nextGroup(from: group.id) { mutateTree("ws.undo.swapped") { $0.swapGroups(group.id, next) } }
        case .zoom:
            toggleZoom(group: group.id)
        case .detach:
            layout.moveTab(tab.id, onto: group.id, zone: "right")
        case .close:
            break
        }
    }

    func localCwd(_ tab: PaneTab) -> String? {
        tab.session?.isLocal ?? true ? tab.cwd : nil
    }

    public func focusNeighbor(_ dir: WsDir) {
        guard stageMode == .grid else { return }
        layout.focusNeighbor(dir)
    }

    public func swapNeighbor(_ dir: WsDir) {
        guard stageMode == .grid, let from = layout.focusedGroup?.id, let to = layout.tree?.neighbor(of: from, dir) else { return }
        mutateTree("ws.undo.swapped") { $0.swapGroups(from, to) }
    }

    @discardableResult
    public func dropExternal(_ payload: CanvasDropPayload, onto target: String, zone: String) -> Bool {
        let placed = place(payload, onto: target, zone: zone)
        if !placed { onDropRejected?() }
        return placed
    }

    private func place(_ payload: CanvasDropPayload, onto target: String, zone: String) -> Bool {
        switch payload {
        case .tab(let id):
            return layout.moveTab(id, onto: target, zone: zone)
        case .project(let path):
            return layout.placeNew(.shell, title: L.s("ws.shellTitle"), cwd: path, onto: target, zone: zone) != nil
        case .session(let ref):
            let meta = sessionMeta?(ref)
            return layout.placeSession(ref, title: meta?.title ?? ref.id, cwd: meta?.cwd, onto: target, zone: zone) != nil
        case .file(let path):
            let dir = path.hasSuffix("/") && path.count > 1 ? String(path.dropLast()) : (path as NSString).deletingLastPathComponent
            guard !dir.isEmpty else { return false }
            let title = L.f("files.tab", (dir as NSString).lastPathComponent)
            return layout.placeNew(.files, title: title, cwd: dir, onto: target, zone: zone) != nil
        }
    }
}
