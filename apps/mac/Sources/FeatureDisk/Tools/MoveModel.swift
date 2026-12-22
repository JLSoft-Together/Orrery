import Foundation
import Observation
import OrreryBridge
import OrreryUI

public struct MoveCandidate: Sendable, Equatable, Identifiable {
    public var id: String
    public var path: String
    public var kind: String
    public var size: Double?
    public var block: String?
    public var guide: Bool
}

public struct MoveVolume: Sendable, Equatable, Identifiable {
    public var mount: String
    public var label: String
    public var free: Double
    public var total: Double
    public var reason: String?
    public var id: String { mount }
}

public struct MovePlan: Sendable, Equatable {
    public var id: String
    public var candidate: String
    public var source: String
    public var target: String
    public var bytes: Double
    public var need: Double
    public var free: Double
}

public struct MoveRecord: Sendable, Equatable, Identifiable {
    public var id: String
    public var source: String
    public var target: String
    public var bytes: Double
    public var back: Bool
    public var leftover: String?
}

public struct MovePending: Sendable, Equatable, Identifiable {
    public var id: String
    public var kind: String
    public var stage: String
    public var source: String
    public var target: String

    public var actions: [String] {
        if kind == "move" { return stage == "linked" ? ["finish", "restore"] : ["restore"] }
        switch stage {
        case "linked": return ["finish"]
        case "renamed": return ["finish", "restore"]
        default: return ["restore"]
        }
    }
}

public struct MoveState: Sendable, Equatable {
    public var moves: [MoveRecord] = []
    public var pending: [MovePending] = []
    public var running: String?
}

@MainActor
@Observable
public final class MoveModel {
    public let hub: ChannelHub
    public private(set) var candidates: Load<[MoveCandidate]> = .idle
    public private(set) var state: Load<MoveState> = .idle
    public private(set) var chosen: String?
    public private(set) var volumes: Load<[MoveVolume]> = .idle
    public private(set) var plan: MovePlan?
    public private(set) var planning = false
    public private(set) var running = false
    public private(set) var progress: (phase: String, bytes: Double, total: Double)?
    public private(set) var notice: ToolNotice?
    @ObservationIgnored private var listGeneration = 0
    @ObservationIgnored private var pickGeneration = 0

    public init(hub: ChannelHub) {
        self.hub = hub
    }

    public func load() async {
        listGeneration += 1
        let mine = listGeneration
        if candidates.value == nil { candidates = .loading }
        if state.value == nil { state = .loading }
        async let c = hub.call("ccm:diskmove-list", [])
        async let s = hub.call("ccm:diskmove-state", [])
        let (list, now) = await (c, s)
        guard mine == listGeneration else { return }
        candidates = Load.from(list, Self.parseCandidates)
        state = Load.from(now, Self.parseState)
    }

    public func pick() async {
        guard !running else { return }
        notice = nil
        switch await hub.call("ccm:diskmove-pick", []) {
        case .failure(let e): notice = .channel(e)
        case .success(let v):
            guard let c = Self.parseCandidate(v) else { return }
            var all = candidates.value ?? []
            all.removeAll { $0.id == c.id }
            all.insert(c, at: 0)
            candidates = .ready(all)
        }
    }

    public func choose(_ c: MoveCandidate) async {
        guard !running, c.block == nil, !c.guide else { return }
        pickGeneration += 1
        let mine = pickGeneration
        chosen = c.id
        plan = nil
        planning = false
        notice = nil
        volumes = .loading
        let reply = await hub.call("ccm:diskmove-volumes", [.object(["candidate": .string(c.id)])])
        guard mine == pickGeneration else { return }
        volumes = Load.from(reply, Self.parseVolumes)
    }

    public func makePlan(_ volume: MoveVolume) async {
        guard !running, !planning, volume.reason == nil, let candidate = chosen else { return }
        pickGeneration += 1
        let mine = pickGeneration
        planning = true
        plan = nil
        notice = nil
        let reply = await hub.call("ccm:diskmove-plan", [.object(["candidate": .string(candidate), "volume": .string(volume.mount)])])
        guard mine == pickGeneration else { return }
        planning = false
        switch reply {
        case .failure(let e): notice = .channel(e)
        case .success(let v):
            if let p = v["plan"], let id = p["id"]?.string {
                plan = MovePlan(
                    id: id, candidate: ToolParse.str(p["candidate"]), source: ToolParse.str(p["source"]), target: ToolParse.str(p["target"]),
                    bytes: ToolParse.num(p["bytes"]), need: ToolParse.num(p["need"]), free: ToolParse.num(p["free"])
                )
            } else {
                notice = .code(v["error"]?.string ?? "failed")
            }
        }
    }

    public func run() async {
        guard !running, let p = plan else { return }
        guard candidates.value?.contains(where: { $0.id == p.candidate && $0.path == p.source && $0.block == nil }) == true else {
            plan = nil
            notice = .listChanged
            return
        }
        plan = nil
        await execute("ccm:diskmove-run", .object(["plan": .string(p.id)]), done: L.s("m6.move.moved"))
    }

    public func back(_ record: MoveRecord) async {
        guard !running, !record.back else { return }
        guard state.value?.moves.contains(record) == true else {
            notice = .listChanged
            return
        }
        await execute("ccm:diskmove-back", .object(["move": .string(record.id)]), done: L.s("m6.move.returned"))
    }

    public func recover(_ pending: MovePending, action: String) async {
        guard !running, pending.actions.contains(action) else { return }
        guard state.value?.pending.contains(pending) == true else {
            notice = .listChanged
            return
        }
        await execute("ccm:diskmove-recover", .object(["pending": .string(pending.id), "action": .string(action)]), done: L.s("m6.move.recovered"))
    }

    public func cancel() async {
        guard running else { return }
        if case .failure(let e) = await hub.call("ccm:diskmove-cancel", []) { notice = .channel(e) }
    }

    private func execute(_ channel: String, _ args: JSONValue, done: String) async {
        running = true
        progress = nil
        notice = nil
        let reply = await hub.call(channel, [args])
        running = false
        progress = nil
        switch reply {
        case .failure(let e): notice = .channel(e)
        case .success(let v): notice = Self.outcome(v, done: done)
        }
        chosen = nil
        volumes = .idle
        await load()
    }

    static func outcome(_ v: JSONValue, done: String) -> ToolNotice {
        if ToolParse.flag(v["ok"]) {
            if let l = v["leftover"]?.string { return .warning(done + " " + L.f("m6.move.leftover", l)) }
            return .info(done)
        }
        if ToolParse.flag(v["cancelled"]) { return .cancelled }
        let code = v["error"]?.string ?? "failed"
        var text = L.f("m6.failed", DiskReason.text(code))
        if let h = v["holder"]?.string { text += " " + L.f("m6.move.holder", h) }
        if let back = v["rolledBack"]?.bool { text += " " + L.s(back ? "m6.move.rolledBack" : "m6.move.notRolledBack") }
        if let l = v["leftover"]?.string { text += " " + L.f("m6.move.leftover", l) }
        return .error(text)
    }

    func handle(_ ev: ChannelEvent) {
        guard ev.name == "ccm:diskmove-progress", running else { return }
        let p = ev.payload
        progress = (ToolParse.str(p["phase"]), ToolParse.num(p["bytes"]), ToolParse.num(p["total"]))
    }

    static func parseCandidate(_ c: JSONValue) -> MoveCandidate? {
        guard let id = c["id"]?.string, let path = c["path"]?.string else { return nil }
        return MoveCandidate(id: id, path: path, kind: c["kind"]?.string ?? "picked", size: c["size"]?.number, block: c["block"]?.string, guide: ToolParse.flag(c["guide"]))
    }

    static func parseCandidates(_ v: JSONValue) -> [MoveCandidate] {
        ToolParse.list(v).compactMap(parseCandidate).filter { $0.block != "missing" }
    }

    static func parseVolumes(_ v: JSONValue) -> [MoveVolume] {
        ToolParse.list(v).compactMap { x in
            x["mount"]?.string.map {
                MoveVolume(
                    mount: $0, label: ToolParse.str(x["label"]), free: ToolParse.num(x["free"]), total: ToolParse.num(x["total"]),
                    reason: ToolParse.flag(x["ok"]) ? nil : (x["reason"]?.string ?? "unknown")
                )
            }
        }
    }

    static func parseState(_ v: JSONValue) -> MoveState {
        MoveState(
            moves: ToolParse.list(v["moves"]).compactMap { m in
                m["id"]?.string.map {
                    MoveRecord(
                        id: $0, source: ToolParse.str(m["source"]), target: ToolParse.str(m["target"]), bytes: ToolParse.num(m["bytes"]),
                        back: m["state"]?.string == "back", leftover: m["leftover"]?.string
                    )
                }
            },
            pending: ToolParse.list(v["pending"]).compactMap { p in
                p["id"]?.string.map {
                    MovePending(id: $0, kind: ToolParse.str(p["kind"]), stage: ToolParse.str(p["stage"]), source: ToolParse.str(p["source"]), target: ToolParse.str(p["target"]))
                }
            },
            running: v["running"]?.string
        )
    }
}
