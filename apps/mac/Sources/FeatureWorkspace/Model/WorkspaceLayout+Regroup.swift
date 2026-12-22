import Foundation
import OrreryBridge

public struct RegroupSession: Sendable, Equatable {
    public var ref: SessionRef
    public var title: String
    public var cwd: String?

    public init(ref: SessionRef, title: String, cwd: String?) {
        self.ref = ref
        self.title = title
        self.cwd = cwd
    }
}

extension WorkspaceLayout {
    public func tab(for ref: SessionRef) -> PaneTab? {
        allTabs.first { $0.session == ref }
    }

    public func canMerge(_ refs: [SessionRef]) -> Bool {
        let unique = Set(refs)
        guard unique.count > 1 else { return false }
        var slots: Set<String?> = []
        var unopened = false
        for ref in unique {
            if let id = tab(for: ref)?.id, let group = group(of: id) { slots.insert(group.id) } else { unopened = true }
        }
        return unopened || slots.count > 1
    }

    public func canSplit(_ refs: [SessionRef]) -> Bool {
        refs.contains { ref in
            guard let id = tab(for: ref)?.id, let group = group(of: id) else { return false }
            return canDetach(group: group.id)
        }
    }

    public func moveTargets(_ ref: SessionRef) -> [(group: PaneGroup, index: Int)] {
        let own = tab(for: ref).flatMap { group(of: $0.id)?.id }
        return groups.enumerated().filter { $0.element.id != own && !$0.element.tabs.isEmpty }.map { ($0.element, $0.offset) }
    }

    @discardableResult
    public mutating func merge(_ sessions: [RegroupSession]) -> Bool {
        guard canMerge(sessions.map(\.ref)), let anchor = sessions.first(where: { tab(for: $0.ref) != nil }) ?? sessions.first else { return false }
        if tab(for: anchor.ref) == nil { openSession(anchor.ref, title: anchor.title, cwd: anchor.cwd) }
        for session in sessions where session.ref != anchor.ref {
            guard let id = tab(for: anchor.ref)?.id, let target = group(of: id)?.id else { return false }
            placeSession(session.ref, title: session.title, cwd: session.cwd, onto: target, zone: "center")
        }
        if let id = tab(for: anchor.ref)?.id { activate(id) }
        return true
    }

    @discardableResult
    public mutating func move(_ session: RegroupSession, toGroup target: String) -> Bool {
        placeSession(session.ref, title: session.title, cwd: session.cwd, onto: target, zone: "center") != nil
    }

    @discardableResult
    public mutating func detach(_ ref: SessionRef) -> Bool {
        guard let id = tab(for: ref)?.id, let group = group(of: id), canDetach(group: group.id) else { return false }
        return moveTab(id, onto: group.id, zone: "right")
    }

    @discardableResult
    public mutating func split(_ refs: [SessionRef]) -> Int {
        refs.reduce(0) { $0 + (detach($1) ? 1 : 0) }
    }
}
