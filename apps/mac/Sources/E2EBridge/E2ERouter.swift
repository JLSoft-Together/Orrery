import AppKit
import Foundation
import OrreryBridge

@MainActor
public final class E2ERouter {
    let ui: any E2EUI
    let hooks: E2EHostHooks
    let metrics: E2EMetrics
    let pollNs: UInt64

    public init(ui: any E2EUI, hooks: E2EHostHooks, metrics: E2EMetrics, pollMs: Int = 16) {
        self.ui = ui
        self.hooks = hooks
        self.metrics = metrics
        pollNs = UInt64(pollMs) * 1_000_000
    }

    public func targetsAgentPane() -> Bool { hooks.agentFocus?() ?? ui.hasAgentFocus() }

    public func run(name: String, args: JSONValue) async throws(E2EFailure) -> JSONValue {
        switch name {
        case "tree":
            let t = try E2EQuery.tree(try ui.snapshot(), from: args.at("root")?.string, depth: args.at("depth")?.int, visibleOnly: args.at("visible")?.bool ?? false)
            return t.json
        case "find": return try find(args)
        case "text":
            let n = try locate(try need(args, "id"))
            return .string(n.value.isEmpty ? n.label : n.value)
        case "click":
            guard let id = args.at("id")?.string ?? args.at("node")?.string else { throw .badArgs("click needs id") }
            let mods = args.at("mods")?.array?.compactMap(\.string) ?? []
            let hit = try ui.click(id: id, button: args.at("button")?.string, count: args.at("count")?.int ?? 1, mods: mods)
            return .obj(["hit": .obj(["x": .number(hit.x), "y": .number(hit.y)])])
        case "type":
            guard let text = args.at("text")?.string else { throw .badArgs("type needs text") }
            try ui.type(text: text, id: args.at("id")?.string)
            return .obj([:])
        case "key":
            if args.at("os")?.bool == true { throw .unsupported("os-level key input") }
            try ui.key(combo: try need(args, "combo"), id: args.at("id")?.string)
            return .obj([:])
        case "scroll":
            let off = try ui.scroll(id: try need(args, "id"), dx: args.at("dx")?.number ?? 0, dy: args.at("dy")?.number ?? 0, to: args.at("to")?.string)
            return .obj(["offset": .number(off)])
        case "screenshot":
            return try ui.screenshot(target: try need(args, "target"), id: args.at("id")?.string, scale: args.at("scale")?.number, name: try need(args, "name"))
        case "waitFor": return try await waitFor(args)
        case "metrics":
            let m = metrics.read(windowMs: args.at("window")?.int)
            return .obj(["rssPrivate": .number(m["rssPrivate"] ?? 0), "cpu": .number(m["cpu"] ?? 0), "threads": .number(m["threads"] ?? 0), "handles": .number(m["handles"] ?? 0),
                         "frames": metrics.clock.stats(windowMs: args.at("window")?.int ?? 1000).json])
        case "window":
            try ui.window(op: try need(args, "op"), w: args.at("w")?.int, h: args.at("h")?.int)
            return .obj([:])
        case "app": return try appOp(args)
        case "vm":
            guard let f = hooks.vm else { throw .unsupported("vm") }
            return try f(try need(args, "slice"))
        case "menu":
            guard let menu = hooks.mainMenu?() ?? NSApp.mainMenu else { throw .notFound("no main menu") }
            try E2EMenu.perform(args.at("path")?.array?.compactMap(\.string) ?? [], in: menu)
            return .obj([:])
        case "status-item": return try statusItem(args)
        case "answer": return try E2ECommon.answer(dialog: try need(args, "dialog"), value: args.at("value") ?? .null)
        case "notify-log": return E2ECommon.notifyLog(since: args.at("since")?.number.map { UInt64(max($0, 0)) })
        case "toast-reply":
            guard let f = hooks.toastReply else { throw .unsupported("toast-reply") }
            return try await f(try need(args, "id"), args.at("text")?.string ?? "", args.at("op")?.string)
        case "terminal.text":
            guard let f = hooks.terminalText else { throw .unsupported("terminal.text") }
            let rows = try f(try need(args, "paneId"))
            let from = min(max(args.at("from")?.int ?? 0, 0), rows.count)
            let to = min(max(args.at("to")?.int ?? rows.count, from), rows.count)
            return .array(rows[from..<to].map(JSONValue.string))
        case "prefs.get":
            guard let f = hooks.prefsGet else { throw .unsupported("prefs.get") }
            return try f(try need(args, "key"))
        case "prefs.set":
            guard let f = hooks.prefsSet else { throw .unsupported("prefs.set") }
            return try f(try need(args, "key"), args.at("value") ?? .null)
        case "seed":
            guard let f = hooks.seed else { throw .unsupported("seed") }
            return try await f(try need(args, "fixture"), args.at("args") ?? .obj([:]))
        default: throw .unsupported(name)
        }
    }

    func need(_ args: JSONValue, _ key: String) throws(E2EFailure) -> String {
        guard let v = args.at(key)?.string else { throw .badArgs("missing \(key)") }
        return v
    }

    func locate(_ id: String) throws(E2EFailure) -> E2ENode {
        try E2EQuery.pickOne(try ui.snapshot().flat.filter { $0.id == id }, what: id)
    }

    func find(_ args: JSONValue) throws(E2EFailure) -> JSONValue {
        let f = E2EQuery.Filter(id: args.at("id")?.string, role: args.at("role")?.string, text: args.at("text")?.string, within: args.at("within")?.string, all: args.at("all")?.bool ?? false)
        let hits = try E2EQuery.matches(try ui.snapshot(), f)
        if f.all { return .array(hits.map(\.json)) }
        return try E2EQuery.pickOne(hits, what: f.id ?? f.text ?? f.role ?? "*").json
    }

    func appOp(_ args: JSONValue) throws(E2EFailure) -> JSONValue {
        let ms = args.at("ms")?.int ?? 100
        switch try need(args, "op") {
        case "quit":
            ui.quit(after: ms)
            return .obj([:])
        case "crash":
            let at = args.at("where")?.string ?? "ui"
            guard at == "ui" || at == "host-thread" else { throw .unsupported("crash where=\(at)") }
            ui.crash(after: ms)
            return .obj([:])
        case "open-link":
            guard let f = hooks.openLink else { throw .unsupported("app open-link") }
            return try f(try need(args, "url"))
        case "restart", "lag", "evict", "clock": throw .unsupported("app \(args.at("op")?.string ?? "")")
        case let other: throw .badArgs("bad app op \(other)")
        }
    }

    func statusItem(_ args: JSONValue) throws(E2EFailure) -> JSONValue {
        switch try need(args, "op") {
        case "read":
            guard let f = hooks.statusRead else { throw .unsupported("status-item") }
            return try f()
        case "click":
            guard let f = hooks.statusClick else { throw .unsupported("status-item") }
            return try f(try need(args, "id"))
        case let other: throw .badArgs("bad op \(other)")
        }
    }

    func waitFor(_ args: JSONValue) async throws(E2EFailure) -> JSONValue {
        guard let cond = args.at("cond") else { throw .badArgs("waitFor needs cond") }
        let timeout = args.at("timeoutMs")?.int ?? 5000
        let start = ContinuousClock.now
        let deadline = start + .milliseconds(timeout)
        var lastSig = E2EQuery.signature(try ui.snapshot())
        var quietSince = ContinuousClock.now
        while true {
            let now = ContinuousClock.now
            let done: Bool
            if let idle = cond.at("idle")?.int {
                let sig = E2EQuery.signature(try ui.snapshot())
                if sig != lastSig {
                    lastSig = sig
                    quietSince = now
                }
                done = now - quietSince >= .milliseconds(idle)
            } else if let metric = cond.at("metric")?.string {
                done = try metricMet(metric, op: cond.at("op")?.string ?? "", value: cond.at("value")?.number ?? 0)
            } else {
                done = try E2EQuery.nodeMet(cond, try ui.snapshot())
            }
            if done {
                let d = now - start
                let ms = Int(d.components.seconds) * 1000 + Int(d.components.attoseconds / 1_000_000_000_000_000)
                return .obj(["elapsedMs": .number(Double(ms))])
            }
            if now >= deadline { throw E2EFailure(.timeout, "waitFor condition not met", timeoutMs: timeout) }
            try? await Task.sleep(nanoseconds: pollNs)
        }
    }

    func metricMet(_ metric: String, op: String, value: Double) throws(E2EFailure) -> Bool {
        let m = metrics.read(windowMs: nil)
        guard let v = m[metric] else { throw .badArgs("unknown metric \(metric)") }
        switch op {
        case "<", "lt": return v < value
        case "<=", "le": return v <= value
        case ">", "gt": return v > value
        case ">=", "ge": return v >= value
        case "==", "eq": return v == value
        default: throw .badArgs("bad op \(op)")
        }
    }
}
