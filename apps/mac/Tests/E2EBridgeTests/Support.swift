import AppKit
import Foundation
@testable import E2EBridge
import OrreryBridge

func box(_ x: Double, _ y: Double, _ w: Double, _ h: Double) -> E2EBounds { E2EBounds(x: x, y: y, w: w, h: h) }

func node(_ id: String, _ role: String = "button", label: String = "", value: String = "", at b: E2EBounds = box(0, 0, 10, 10), enabled: Bool = true, visible: Bool = true, children: [E2ENode] = []) -> E2ENode {
    E2ENode(id: id, role: role, label: label, value: value, bounds: b, enabled: enabled, focused: false, visible: visible, children: children)
}

func sampleRoot() -> E2ENode {
    node("window", "window", at: box(0, 0, 400, 300), children: [
        node("rail.row.s-1", "row", label: "alpha", at: box(0, 0, 100, 20)),
        node("rail.row.s-2", "row", label: "beta", at: box(0, 20, 100, 20)),
        node("kit.button.save", "button", label: "Save", at: box(200, 10, 60, 20), children: [node("kit.button.save.icon", "image", at: box(205, 12, 10, 10))]),
        node("kit.button.off", "button", label: "Off", enabled: false),
        node("kit.chip.hidden", "button", visible: false),
    ])
}

@MainActor
final class FakeUI: E2EUI {
    var root = sampleRoot()
    var log: [String] = []
    var agent = false

    func snapshot() throws(E2EFailure) -> E2ENode { root }

    func click(id: String, button: String?, count: Int, mods: [String]) throws(E2EFailure) -> E2EBounds {
        let n = try E2EQuery.pickOne(root.flat.filter { $0.id == id }, what: id)
        if !n.enabled { throw E2EFailure(.disabled, "\(id) is disabled") }
        if !n.visible { throw E2EFailure(.offscreen, "\(id) is outside the window") }
        log.append("click:\(id):\(button ?? "left"):\(count):\(mods.joined(separator: ","))")
        let c = n.bounds.center
        return box(c.x, c.y, 0, 0)
    }

    func type(text: String, id: String?) throws(E2EFailure) {
        if id == nil, agent { throw .forbidden("input into agent pane is not allowed") }
        log.append("type:\(text)")
    }

    func key(combo: String, id: String?) throws(E2EFailure) {
        _ = try E2EKeyCombo.parse(combo)
        log.append("key:\(combo)")
    }

    func scroll(id: String, dx: Double, dy: Double, to: String?) throws(E2EFailure) -> Double {
        log.append("scroll:\(id):\(dy):\(to ?? "")")
        return dy
    }

    func screenshot(target: String, id: String?, scale: Double?, name: String) throws(E2EFailure) -> JSONValue {
        log.append("shot:\(name)")
        return .obj(["path": .string("/tmp/\(name).png"), "w": .number(1), "h": .number(1)])
    }

    func window(op: String, w: Int?, h: Int?) throws(E2EFailure) { log.append("window:\(op)") }
    func hasAgentFocus() -> Bool { agent }
    func quit(after ms: Int) { log.append("quit:\(ms)") }
    func crash(after ms: Int) { log.append("crash:\(ms)") }
}

@MainActor
func makeRouter(_ ui: FakeUI, hooks: E2EHostHooks = E2EHostHooks()) -> E2ERouter {
    let clock = E2EFrameClock()
    return E2ERouter(ui: ui, hooks: hooks, metrics: E2EMetrics(clock: clock, probe: { E2EProcSample(rssPrivate: 1000, cpuSeconds: 1, threads: 3, handles: 4) }), pollMs: 2)
}
