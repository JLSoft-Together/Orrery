import AppKit
import Foundation
import OrreryBridge

@MainActor
public protocol E2EUI {
    func snapshot() throws(E2EFailure) -> E2ENode
    func click(id: String, button: String?, count: Int, mods: [String]) throws(E2EFailure) -> E2EBounds
    func type(text: String, id: String?) throws(E2EFailure)
    func key(combo: String, id: String?) throws(E2EFailure)
    func scroll(id: String, dx: Double, dy: Double, to: String?) throws(E2EFailure) -> Double
    func screenshot(target: String, id: String?, scale: Double?, name: String) throws(E2EFailure) -> JSONValue
    func window(op: String, w: Int?, h: Int?) throws(E2EFailure)
    func hasAgentFocus() -> Bool
    func quit(after ms: Int)
    func crash(after ms: Int)
}

@MainActor
public final class AppKitUI: E2EUI {
    let outDir: URL
    let agentFocusProbe: @MainActor () -> Bool
    var warmed = false

    public init(outDir: URL, agentFocusProbe: @escaping @MainActor () -> Bool = { false }) {
        self.outDir = outDir
        self.agentFocusProbe = agentFocusProbe
        AppKitAXNode.enableAccessibility()
    }

    public static func primaryWindow() -> NSWindow? {
        let ws = NSApp.windows.filter { $0.isVisible && $0.contentView != nil && !($0 is NSPanel) }
        return ws.first(where: { $0.isMainWindow }) ?? ws.first ?? NSApp.keyWindow ?? NSApp.windows.first(where: { $0.contentView != nil })
    }

    func primary() throws(E2EFailure) -> NSWindow {
        guard let w = Self.primaryWindow() else { throw .notFound("no window") }
        return w
    }

    public func snapshot() throws(E2EFailure) -> E2ENode {
        let main = try primary()
        let map = E2EFrameMap(windowFrame: main.frame)
        var kids: [E2ENode] = []
        if let v = main.contentView {
            kids = E2ENodeBuilder.build(AppKitAXNode(v), map: map)
            if kids.isEmpty, !warmed {
                warmed = true
                RunLoop.current.run(until: Date().addingTimeInterval(0.3))
                kids = E2ENodeBuilder.build(AppKitAXNode(v), map: map)
            }
        }
        for (i, w) in NSApp.windows.enumerated() where w !== main && w.isVisible && !(w is NSPanel && w.contentView == nil) {
            guard let v = w.contentView else { continue }
            let id = w.identifier?.rawValue.isEmpty == false ? w.identifier!.rawValue : "window.\(i)"
            let b = map.bounds(of: w.frame)
            kids.append(E2ENode(id: id, role: w is NSPanel ? "dialog" : "window", label: w.title, bounds: b, focused: w.isKeyWindow, children: E2ENodeBuilder.build(AppKitAXNode(v), map: map)))
        }
        return E2ENode(id: "window", role: "window", label: main.title, bounds: map.windowBounds, enabled: true, focused: main.isKeyWindow, visible: main.isVisible, children: kids)
    }

    func locate(_ id: String) throws(E2EFailure) -> E2ENode {
        let root = try snapshot()
        let hits = root.flat.filter { $0.id == id }
        return try E2EQuery.pickOne(hits, what: id)
    }

    func actionable(_ n: E2ENode) throws(E2EFailure) {
        if !n.enabled { throw E2EFailure(.disabled, "\(n.id) is disabled") }
        if !n.visible { throw E2EFailure(.offscreen, "\(n.id) is outside the window") }
    }

    func windowAt(_ p: CGPoint) -> NSWindow? {
        NSApp.orderedWindows.first { $0.isVisible && $0.frame.contains(p) } ?? NSApp.windows.first { $0.isVisible && $0.frame.contains(p) }
    }

    func mouse(_ type: NSEvent.EventType, at p: CGPoint, in w: NSWindow, clicks: Int, mods: NSEvent.ModifierFlags) -> NSEvent? {
        NSEvent.mouseEvent(with: type, location: w.convertPoint(fromScreen: p), modifierFlags: mods, timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: w.windowNumber, context: nil, eventNumber: 0, clickCount: clicks, pressure: type == .leftMouseUp || type == .rightMouseUp ? 0 : 1)
    }

    func clickAt(_ p: CGPoint, button: String?, count: Int, mods: NSEvent.ModifierFlags) throws(E2EFailure) {
        guard let w = windowAt(p) else { throw E2EFailure(.offscreen, "no window at point") }
        let right = button == "right"
        if button != nil, !["left", "right"].contains(button!) { throw .badArgs("bad button \(button!)") }
        if !w.isKeyWindow, w.canBecomeKey { w.makeKey() }
        for n in 1...max(count, 1) {
            guard let d = mouse(right ? .rightMouseDown : .leftMouseDown, at: p, in: w, clicks: n, mods: mods),
                  let u = mouse(right ? .rightMouseUp : .leftMouseUp, at: p, in: w, clicks: n, mods: mods) else { throw .badArgs("cannot build mouse event") }
            w.sendEvent(d)
            w.sendEvent(u)
        }
    }

    public func click(id: String, button: String?, count: Int, mods: [String]) throws(E2EFailure) -> E2EBounds {
        let n = try locate(id)
        try actionable(n)
        let flags = try E2EKeyCombo.modifiers(mods)
        let main = try primary()
        let c = n.bounds.center
        if !NSApp.isActive, id.hasPrefix("kit.row."), button == nil || button == "left", count == 1, mods.isEmpty,
           let view = main.contentView, AppKitAXNode(view).child(id: id)?.press() == true {
            return E2EBounds(x: c.x, y: c.y, w: 0, h: 0)
        }
        try clickAt(E2EFrameMap(windowFrame: main.frame).screenPoint(x: c.x, y: c.y), button: button, count: count, mods: flags)
        return E2EBounds(x: c.x, y: c.y, w: 0, h: 0)
    }

    func keyOrPrimary() throws(E2EFailure) -> NSWindow {
        if let k = NSApp.keyWindow { return k }
        return try primary()
    }

    func guardAgent(_ id: String?) throws(E2EFailure) {
        if id == nil, agentFocusProbe() { throw .forbidden("input into agent pane is not allowed") }
    }

    func focus(_ id: String?) throws(E2EFailure) {
        guard let id else { return }
        _ = try click(id: id, button: nil, count: 1, mods: [])
    }

    public func type(text: String, id: String?) throws(E2EFailure) {
        try guardAgent(id)
        try focus(id)
        let w = try keyOrPrimary()
        guard let client = w.firstResponder as? any NSTextInputClient else {
            throw E2EFailure(.notFound, "no text input has focus")
        }
        client.insertText(text, replacementRange: NSRange(location: NSNotFound, length: 0))
    }

    public func key(combo: String, id: String?) throws(E2EFailure) {
        try guardAgent(id)
        try focus(id)
        let parsed = try E2EKeyCombo.parse(combo)
        let win = try keyOrPrimary()
        for e in parsed.events(windowNumber: win.windowNumber) { NSApp.sendEvent(e) }
    }

    static func scrollView(in window: NSWindow, at screen: CGPoint) -> NSScrollView? {
        guard let root = window.contentView else { return nil }
        let point = window.convertPoint(fromScreen: screen)
        var found: NSScrollView?
        var queue: [NSView] = [root]
        while !queue.isEmpty {
            let v = queue.removeFirst()
            guard !v.isHidden, v.convert(v.bounds, to: nil).contains(point) else { continue }
            if let s = v as? NSScrollView { found = s }
            queue.append(contentsOf: v.subviews)
        }
        return found
    }

    static func move(_ area: NSScrollView, dx: Double, dy: Double) {
        guard let doc = area.documentView else { return }
        let clip = area.contentView
        let sign: Double = doc.isFlipped ? 1 : -1
        let maxX = max(0, doc.frame.width - clip.bounds.width)
        let maxY = max(0, doc.frame.height - clip.bounds.height)
        let x = min(max(0, clip.bounds.origin.x + dx), maxX)
        let y = min(max(0, clip.bounds.origin.y + dy * sign), maxY)
        clip.scroll(to: NSPoint(x: x, y: y))
        area.reflectScrolledClipView(clip)
    }

    public func scroll(id: String, dx: Double, dy: Double, to: String?) throws(E2EFailure) -> Double {
        let n = try locate(id)
        try actionable(n)
        let main = try primary()
        let map = E2EFrameMap(windowFrame: main.frame)
        let ddx = dx
        var ddy = dy
        if let to {
            switch to {
            case "start": ddy = -100_000
            case "end": ddy = 100_000
            default:
                let row = try locate(to)
                ddy = row.bounds.center.y - n.bounds.center.y
            }
        }
        let c = n.bounds.center
        let p = map.screenPoint(x: c.x, y: c.y)
        guard let w = windowAt(p) else { throw E2EFailure(.offscreen, "no window at point") }
        if to != nil || !NSApp.isActive, let area = Self.scrollView(in: w, at: p) {
            Self.move(area, dx: ddx, dy: ddy)
            return ddy
        }
        let steps = abs(ddy) > 5000 ? 20 : 1
        for _ in 0..<steps {
            let sdy = Int32((-ddy / Double(steps)).rounded())
            let sdx = Int32((-ddx / Double(steps)).rounded())
            guard let cg = CGEvent(scrollWheelEvent2Source: nil, units: .pixel, wheelCount: 2, wheel1: sdy, wheel2: sdx, wheel3: 0) else { throw .badArgs("cannot build scroll event") }
            let screenH = NSScreen.screens.first?.frame.height ?? 0
            cg.location = CGPoint(x: p.x, y: screenH - p.y)
            cg.setIntegerValueField(.mouseEventWindowUnderMousePointer, value: Int64(w.windowNumber))
            if let ev = NSEvent(cgEvent: cg) { w.sendEvent(ev) }
        }
        return ddy
    }

    public func screenshot(target: String, id: String?, scale: Double?, name: String) throws(E2EFailure) -> JSONValue {
        let main = try primary()
        var rectInWindow: E2EBounds?
        switch (target, id) {
        case ("window", _): rectInWindow = nil
        case ("element", .some(let id)): rectInWindow = try locate(id).bounds
        default: throw .badArgs("element screenshot needs id")
        }
        return try E2ECapture.save(window: main, bounds: rectInWindow, scale: scale, outDir: outDir, name: name)
    }

    public func window(op: String, w: Int?, h: Int?) throws(E2EFailure) {
        let win = try primary()
        switch op {
        case "hide": win.orderOut(nil)
        case "show": win.makeKeyAndOrderFront(nil)
        case "minimize": win.miniaturize(nil)
        case "resize":
            guard let w, let h else { throw .badArgs("resize needs w and h") }
            var f = win.frame
            f.origin.y += f.height - Double(h)
            f.size = CGSize(width: Double(w), height: Double(h))
            win.setFrame(f, display: true)
        default: throw .badArgs("bad window op \(op)")
        }
    }

    public func hasAgentFocus() -> Bool { agentFocusProbe() }

    public func quit(after ms: Int) {
        DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(ms)) {
            RunLoop.main.perform(inModes: [.common]) { MainActor.assumeIsolated { NSApp.terminate(nil) } }
        }
    }

    public func crash(after ms: Int) {
        DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(ms)) { abort() }
    }
}
