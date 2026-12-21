import CoreGraphics
import Foundation
import OrreryBridge

public enum CanvasDropPayload: Equatable, Sendable {
    case tab(String)
    case project(String)
    case file(String)
    case session(SessionRef)

    public static let sessionPrefix = "ws.session:"
    public static let tabPrefix = "ws.tab:"
    public static let filePrefix = "ws.file:"
    public static let projectPrefix = "project:"

    public static func tabPayload(_ id: String) -> String { tabPrefix + id }
    public static func filePayload(_ path: String) -> String { filePrefix + path }
    public static func sessionPayload(_ ref: SessionRef) -> String { sessionPrefix + SessionPins.key(ref) }

    public static func parse(_ text: String) -> CanvasDropPayload? {
        if text.hasPrefix(tabPrefix) { return nonEmpty(text.dropFirst(tabPrefix.count)).map(CanvasDropPayload.tab) }
        if text.hasPrefix(sessionPrefix) {
            let raw = String(text.dropFirst(sessionPrefix.count))
            guard let i = raw.firstIndex(of: "|") else { return nil }
            let machine = String(raw[..<i]), id = String(raw[raw.index(after: i)...])
            return machine.isEmpty || id.isEmpty ? nil : .session(SessionRef(machine: machine, id: id))
        }
        if text.hasPrefix(filePrefix) { return nonEmpty(text.dropFirst(filePrefix.count)).map(CanvasDropPayload.file) }
        if text.hasPrefix(projectPrefix) {
            guard let raw = nonEmpty(text.dropFirst(projectPrefix.count)), raw.hasPrefix("p:") else { return nil }
            let id = String(raw.dropFirst(2))
            guard !id.contains("|"), id.hasPrefix("/") else { return nil }
            return .project(id)
        }
        return nil
    }

    private static func nonEmpty(_ s: Substring) -> String? { s.isEmpty ? nil : String(s) }
}

public struct CanvasDropHit: Equatable, Sendable {
    public var group: String
    public var rect: CGRect
    public var zone: String?
}

public enum CanvasDropGeometry {
    public static let slop: CGFloat = 6
    public static let minPane: Double = 220

    public static func group(at point: CGPoint, rects: [String: CGRect]) -> (id: String, rect: CGRect)? {
        for key in rects.keys.sorted() {
            if let r = rects[key], r.contains(point) { return (key, r) }
        }
        return nil
    }

    public static func zone(at point: CGPoint, in rect: CGRect) -> String? {
        for tile in WsCompass.tiles(rect) {
            let r = CGRect(x: tile.left, y: tile.top, width: tile.size, height: tile.size).insetBy(dx: -slop, dy: -slop)
            if r.contains(point) { return tile.zone }
        }
        return nil
    }

    public static func hit(at point: CGPoint, rects: [String: CGRect]) -> CanvasDropHit? {
        guard let g = group(at: point, rects: rects) else { return nil }
        return CanvasDropHit(group: g.id, rect: g.rect, zone: zone(at: point, in: g.rect))
    }

    public static func preview(_ rect: CGRect, zone: String) -> CGRect {
        switch zone {
        case "left": CGRect(x: rect.minX, y: rect.minY, width: rect.width / 2, height: rect.height)
        case "right": CGRect(x: rect.midX, y: rect.minY, width: rect.width / 2, height: rect.height)
        case "top": CGRect(x: rect.minX, y: rect.minY, width: rect.width, height: rect.height / 2)
        case "bottom": CGRect(x: rect.minX, y: rect.midY, width: rect.width, height: rect.height / 2)
        default: rect
        }
    }

    public static func fits(_ rect: CGRect, zone: String) -> Bool {
        WsCompass.fit(width: rect.width, height: rect.height, zone: zone, min: minPane).ok
    }
}

extension WorkspaceLayout {
    @discardableResult
    mutating func insertTab(_ tab: PaneTab, onto target: String, zone: String) -> Bool {
        guard let ti = index(ofGroup: target) else { return false }
        let edge = WsEdge(rawValue: zone)
        if edge == nil || groups.count >= Self.maxGroups {
            groups[ti].tabs.append(tab)
            groups[ti].activeId = tab.id
            focusedGroupId = target
            return true
        }
        let g = PaneGroup(id: nextId("g"), tabs: [tab], activeId: tab.id)
        attach(g, after: target, row: edge == .left || edge == .right)
        if edge == .left || edge == .top, let edge { _ = moveGroup(g.id, onto: target, edge: edge) }
        focusedGroupId = g.id
        settleFrames()
        return true
    }

    @discardableResult
    public mutating func moveTab(_ tabId: String, onto target: String, zone: String) -> Bool {
        guard let gi = groups.firstIndex(where: { $0.tabs.contains { $0.id == tabId } }), index(ofGroup: target) != nil else { return false }
        let source = groups[gi]
        if source.id == target, source.tabs.count == 1 || zone == "center" { return false }
        guard let ti = source.tabs.firstIndex(where: { $0.id == tabId }) else { return false }
        let tab = source.tabs[ti]
        let leavesEmpty = source.tabs.count == 1
        groups[gi].tabs.remove(at: ti)
        if groups[gi].activeId == tabId {
            let rest = groups[gi].tabs
            groups[gi].activeId = rest.isEmpty ? nil : rest[min(ti, rest.count - 1)].id
        }
        if leavesEmpty {
            let removed = groups.remove(at: gi)
            tree = tree?.removing(removed.id)
            if focusedGroupId == removed.id { focusedGroupId = target }
        }
        return insertTab(tab, onto: target, zone: zone)
    }

    @discardableResult
    public mutating func placeNew(_ source: PaneSource, title: String, cwd: String, onto target: String, zone: String) -> String? {
        if source != .shell, let existing = groups.flatMap(\.tabs).first(where: { $0.source == source && $0.cwd == cwd }) {
            activate(existing.id)
            return existing.id
        }
        let tab = PaneTab(id: nextId("t"), source: source, title: title, cwd: cwd)
        return insertTab(tab, onto: target, zone: zone) ? tab.id : nil
    }

    @discardableResult
    public mutating func placeSession(_ ref: SessionRef, title: String, cwd: String?, onto target: String, zone: String) -> String? {
        if let existing = allTabs.first(where: { $0.session == ref }) {
            return moveTab(existing.id, onto: target, zone: zone) ? existing.id : nil
        }
        let tab = PaneTab(id: nextId("t"), source: .session(ref), title: title, cwd: cwd)
        return insertTab(tab, onto: target, zone: zone) ? tab.id : nil
    }

    public func canDetach(group id: String) -> Bool {
        guard let g = groups.first(where: { $0.id == id }) else { return false }
        return g.tabs.count > 1 && groups.count < Self.maxGroups
    }
}
