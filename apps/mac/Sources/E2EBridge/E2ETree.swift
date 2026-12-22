import AppKit
import Foundation
import OrreryBridge

@MainActor
public protocol E2EAXNode {
    var axIdentifier: String { get }
    var axRole: String { get }
    var axSubrole: String { get }
    var axLabel: String { get }
    var axValue: String { get }
    var axFrame: CGRect { get }
    var axEnabled: Bool { get }
    var axFocused: Bool { get }
    var axChildren: [any E2EAXNode] { get }
}

@MainActor
public struct AppKitAXNode: E2EAXNode {
    let object: NSObject

    public init(_ object: NSObject) {
        self.object = object
    }

    func get(_ getter: String, key: String? = nil) -> Any? {
        guard object.responds(to: NSSelectorFromString(getter)) else { return nil }
        return object.value(forKey: key ?? getter)
    }

    func text(_ getter: String) -> String {
        switch get(getter) {
        case let s as String: s
        case let n as NSNumber: n.stringValue
        default: ""
        }
    }

    public var axIdentifier: String { text("accessibilityIdentifier") }
    public var axRole: String { text("accessibilityRole") }
    public var axSubrole: String { text("accessibilitySubrole") }

    public var axLabel: String {
        let d = text("accessibilityLabel")
        return d.isEmpty ? text("accessibilityTitle") : d
    }

    public var axValue: String { text("accessibilityValue") }

    public var axFrame: CGRect { (get("accessibilityFrame") as? NSValue)?.rectValue ?? .zero }

    public var axEnabled: Bool { (get("isAccessibilityEnabled", key: "accessibilityEnabled") as? NSNumber)?.boolValue ?? true }
    public var axFocused: Bool { (get("isAccessibilityFocused", key: "accessibilityFocused") as? NSNumber)?.boolValue ?? false }

    public var axChildren: [any E2EAXNode] {
        ((get("accessibilityChildren") as? [Any]) ?? []).compactMap { ($0 as? NSObject).map { AppKitAXNode($0) } }
    }

    func child(id: String) -> AppKitAXNode? {
        if axIdentifier == id { return self }
        for case let c as AppKitAXNode in axChildren {
            if let hit = c.child(id: id) { return hit }
        }
        return nil
    }

    func press() -> Bool {
        guard object.responds(to: NSSelectorFromString("accessibilityPerformPress")) else { return false }
        return (object as AnyObject).accessibilityPerformPress?() ?? false
    }

    public static func enableAccessibility() {
        NSApp.accessibilitySetValue(true, forAttribute: NSAccessibility.Attribute(rawValue: "AXEnhancedUserInterface"))
    }
}

public struct E2EFrameMap: Sendable {
    public let windowFrame: CGRect

    public init(windowFrame: CGRect) {
        self.windowFrame = windowFrame
    }

    public func bounds(of screen: CGRect) -> E2EBounds {
        E2EBounds(x: screen.minX - windowFrame.minX, y: windowFrame.maxY - screen.maxY, w: screen.width, h: screen.height)
    }

    public func screenPoint(x: Double, y: Double) -> CGPoint {
        CGPoint(x: windowFrame.minX + x, y: windowFrame.maxY - y)
    }

    public var windowBounds: E2EBounds { E2EBounds(x: 0, y: 0, w: windowFrame.width, h: windowFrame.height) }
}

@MainActor
public enum E2ENodeBuilder {
    public static let maxNodes = 20000
    public static let maxDepth = 64

    public static func build(_ root: any E2EAXNode, map: E2EFrameMap) -> [E2ENode] {
        var budget = maxNodes
        return walk(root, map: map, depth: 0, budget: &budget)
    }

    static func walk(_ n: any E2EAXNode, map: E2EFrameMap, depth: Int, budget: inout Int) -> [E2ENode] {
        guard budget > 0, depth < maxDepth else { return [] }
        budget -= 1
        var kids: [E2ENode] = []
        for c in n.axChildren { kids += walk(c, map: map, depth: depth + 1, budget: &budget) }
        let id = n.axIdentifier
        guard let role = E2ERole.map(axRole: n.axRole, subrole: n.axSubrole, id: id), role != "window" else { return kids }
        let label = n.axLabel
        let keep = !id.isEmpty || E2ERole.interactive.contains(role) || (role == "text" && !label.isEmpty)
        guard keep else { return kids }
        let b = map.bounds(of: n.axFrame)
        let visible = b.w > 0 && b.h > 0 && map.windowBounds.intersects(b)
        return [E2ENode(id: id, role: role, label: label, value: n.axValue, bounds: b, enabled: n.axEnabled, focused: n.axFocused, visible: visible, children: kids)]
    }
}

public enum E2EQuery {
    public static func glob(_ pattern: String, _ text: String) -> Bool {
        let parts = pattern.split(separator: "*", omittingEmptySubsequences: false).map(String.init)
        if parts.count == 1 { return pattern == text }
        var rest = Substring(text)
        for (i, part) in parts.enumerated() {
            if i == 0 {
                guard rest.hasPrefix(part) else { return false }
                rest = rest.dropFirst(part.count)
            } else if i == parts.count - 1 {
                return rest.hasSuffix(part)
            } else {
                guard let r = rest.range(of: part) else { return false }
                rest = rest[r.upperBound...]
            }
        }
        return true
    }

    public struct Filter: Sendable {
        public var id: String?
        public var role: String?
        public var text: String?
        public var within: String?
        public var all = false

        public init(id: String? = nil, role: String? = nil, text: String? = nil, within: String? = nil, all: Bool = false) {
            self.id = id
            self.role = role
            self.text = text
            self.within = within
            self.all = all
        }
    }

    public static func find(_ id: String, in node: E2ENode) -> E2ENode? {
        if node.id == id { return node }
        for c in node.children { if let f = find(id, in: c) { return f } }
        return nil
    }

    public static func matches(_ root: E2ENode, _ f: Filter) throws(E2EFailure) -> [E2ENode] {
        var pool = root.children.flatMap(\.flat)
        if let w = f.within {
            guard let scope = find(w, in: root) else { throw .notFound("no within node \(w)") }
            pool = scope.children.flatMap(\.flat)
        }
        return pool.filter { n in
            (f.id.map { glob($0, n.id) } ?? true) && (f.role.map { $0 == n.role } ?? true) && (f.text.map { n.label.contains($0) || n.value.contains($0) } ?? true)
        }
    }

    public static func pickOne(_ hits: [E2ENode], what: String) throws(E2EFailure) -> E2ENode {
        switch hits.count {
        case 0: throw .notFound("no node \(what)")
        case 1: return hits[0]
        default: throw E2EFailure(.ambiguous, "\(hits.count) nodes match \(what)")
        }
    }

    public static func prune(_ n: E2ENode, depth: Int, visibleOnly: Bool) -> E2ENode {
        var out = n
        if visibleOnly { out.children = out.children.filter(\.visible) }
        out.children = depth <= 0 ? [] : out.children.map { prune($0, depth: depth - 1, visibleOnly: visibleOnly) }
        return out
    }

    public static func tree(_ root: E2ENode, from: String?, depth: Int?, visibleOnly: Bool) throws(E2EFailure) -> E2ENode {
        var start = root
        if let from, from != root.id {
            guard let f = find(from, in: root) else { throw .notFound("no node \(from)") }
            start = f
        }
        return prune(start, depth: depth ?? Int.max, visibleOnly: visibleOnly)
    }

    public static func signature(_ root: E2ENode) -> Int {
        var h = Hasher()
        for n in root.flat {
            h.combine(n.id)
            h.combine(n.label)
            h.combine(n.value)
            h.combine(n.visible)
            h.combine(n.enabled)
            h.combine(Int(n.bounds.x))
            h.combine(Int(n.bounds.y))
            h.combine(Int(n.bounds.w))
            h.combine(Int(n.bounds.h))
        }
        return h.finalize()
    }

    public static func nodeMet(_ c: JSONValue, _ root: E2ENode) throws(E2EFailure) -> Bool {
        guard let id = c.at("id")?.string else { throw .badArgs("cond needs id") }
        let hits = root.flat.filter { glob(id, $0.id) }
        if let n = c.at("count")?.int { return hits.count == n }
        if c.at("hidden")?.bool == true { return hits.allSatisfy { !$0.visible } }
        if hits.isEmpty { return false }
        var ok = true
        if let v = c.at("visible")?.bool { ok = ok && hits.contains { $0.visible == v } }
        if let e = c.at("enabled")?.bool { ok = ok && hits.contains { $0.enabled == e } }
        if let t = c.at("text")?.string { ok = ok && hits.contains { $0.label.contains(t) || $0.value.contains(t) } }
        return ok
    }
}
