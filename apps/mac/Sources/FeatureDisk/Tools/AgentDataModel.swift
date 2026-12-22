import Foundation
import Observation
import OrreryBridge
import OrreryUI

public struct AgentPick: Sendable, Hashable {
    public var agent: String
    public var group: String
}

struct AgentSeen: Sendable, Equatable {
    var files: Double
    var bytes: Double
}

@MainActor
@Observable
public final class AgentDataModel {
    public let hub: ChannelHub
    public var age = 30
    public var stripDays = 30
    public private(set) var state: Load<AgentState> = .idle
    public private(set) var roots: Load<[AgentRoot]> = .idle
    private(set) var picks: [AgentPick: AgentSeen] = [:]
    public private(set) var running: AgentOp?
    public private(set) var stopping = false
    public private(set) var progress: AgentProgress?
    public private(set) var notice: ToolNotice?
    public private(set) var procs: [String] = []
    @ObservationIgnored private var generation = 0

    public init(hub: ChannelHub) {
        self.hub = hub
    }

    public var busy: Bool { running != nil || state.value?.busy != nil }

    public func isPicked(_ agent: String, _ group: String) -> Bool { picks[AgentPick(agent: agent, group: group)] != nil }

    public func pickedGroups(_ agent: String) -> [String] { picks.keys.filter { $0.agent == agent }.map(\.group).sorted() }

    public func pickedBytes(_ agent: String) -> Double { picks.filter { $0.key.agent == agent }.values.reduce(0) { $0 + $1.bytes } }

    public func root(_ agent: String) -> AgentRoot? { roots.value?.first { $0.agent == agent } }

    public func place(_ agent: String) -> AgentPlaceData? { state.value?.places.first { $0.agent == agent } }

    public func open() async {
        guard state.value == nil, !state.isLoading, running == nil else { return }
        await refresh()
    }

    public func refresh() async {
        guard running == nil else { return }
        notice = nil
        procs = []
        await load()
        await scan()
    }

    func load() async {
        generation += 1
        let mine = generation
        if state.value == nil { state = .loading }
        let reply = await hub.call("ccm:agentdata-state", [])
        guard mine == generation else { return }
        switch reply {
        case .failure(let e): state = .failed(e)
        case .success(let v): state = AgentText.parseState(v).map { .ready($0) } ?? .failed(.failed(""))
        }
    }

    private func scan() async {
        guard running == nil else { return }
        if roots.value == nil { roots = .loading }
        let (reply, stopped) = await start(.scan, [])
        switch reply {
        case .failure(let e): roots = .failed(e)
        case .success(let v):
            if let next = AgentText.parseRoots(v) {
                roots = .ready(next)
                if prune(), notice == nil { notice = .listChanged }
            } else {
                if roots.value == nil { roots = .idle }
                notice = .warning(L.s(stopped ? "m7.agent.scanStopped" : "m7.agent.err.busy"))
                await load()
            }
        }
    }

    private func start(_ op: AgentOp, _ args: [JSONValue]) async -> (Result<JSONValue, ChannelError>, Bool) {
        running = op
        stopping = false
        progress = nil
        let reply = await hub.call(op.channel, args)
        let stopped = stopping
        running = nil
        stopping = false
        progress = nil
        return (reply, stopped)
    }

    @discardableResult
    private func prune() -> Bool {
        let stale = picks.filter { pick, seen in
            guard let g = root(pick.agent)?.groups.first(where: { $0.id == pick.group }), g.cleanable else { return true }
            return g.files != seen.files || g.bytes != seen.bytes
        }.map(\.key)
        for key in stale { picks[key] = nil }
        return !stale.isEmpty
    }

    public func toggle(_ agent: String, _ group: String) {
        guard !busy, place(agent)?.allows(.clean) == true, let g = root(agent)?.groups.first(where: { $0.id == group }), g.cleanable else { return }
        let key = AgentPick(agent: agent, group: group)
        if picks.removeValue(forKey: key) == nil { picks[key] = AgentSeen(files: g.files, bytes: g.bytes) }
    }

    public func can(_ op: AgentOp, _ agent: String) -> Bool {
        guard !busy, place(agent)?.allows(op) == true else { return false }
        return op != .clean || !pickedGroups(agent).isEmpty
    }

    public func act(_ op: AgentOp, _ agent: String) async {
        guard op != .scan, can(op, agent) else { return }
        notice = nil
        procs = []
        let arg: [String: JSONValue]
        switch op {
        case .clean:
            if prune() {
                notice = .listChanged
                return
            }
            arg = ["agent": .string(agent), "groups": ToolParse.strings(pickedGroups(agent)), "olderDays": .number(Double(age))]
        case .strip: arg = ["minDays": .number(Double(stripDays))]
        default: arg = ["agent": .string(agent)]
        }
        let (reply, stopped) = await start(op, [.object(arg)])
        var rescan = stopped
        let note: ToolNotice
        switch reply {
        case .failure(let e):
            note = .channel(e)
        case .success(let v):
            let ok = ToolParse.flag(v["ok"])
            rescan = rescan || ok || v["error"]?.string == "failed"
            procs = AgentText.procs(v)
            note = Self.note(op, v, ok: ok, stopped: stopped)
        }
        if op == .clean && rescan { picks = [:] }
        notice = note
        await load()
        if rescan { await scan() }
    }

    static func note(_ op: AgentOp, _ v: JSONValue, ok: Bool, stopped: Bool) -> ToolNotice {
        if !ok {
            let text = AgentText.failure(op, v, stopped: stopped)
            return v["error"]?.string == "cancelled" && !stopped ? .info(text) : .error(text)
        }
        var text = AgentText.success(op, v)
        let skipped = Int(ToolParse.num(v["skipped"]))
        if skipped > 0 { text += " " + L.f("m7.agent.skipped", "\(skipped)") }
        let partial = stopped && [AgentOp.clean, .strip, .delete].contains(op)
        if partial { text += " " + L.s("m7.agent.stoppedEarly") }
        return partial || skipped > 0 ? .warning(text) : .info(text)
    }

    public func cancel() async {
        guard busy, !stopping else { return }
        stopping = running != nil
        let reply = await hub.call("ccm:agentdata-cancel", [])
        switch reply {
        case .success(let v):
            if v.bool == false { stopping = false }
        case .failure(let e):
            stopping = false
            notice = .channel(e)
        }
        if running == nil { await load() }
    }

    func handle(_ ev: ChannelEvent) {
        guard ev.name == "ccm:agentdata-event", let p = AgentText.parseProgress(ev.payload) else { return }
        if let running {
            guard running.progressOp == p.op else { return }
        } else if state.value?.busy == nil {
            return
        }
        progress = p
    }
}
