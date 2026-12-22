import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum OrgSection: String, Sendable, CaseIterable {
    case sources, rules, plan, runs, junk
}

@MainActor
@Observable
public final class OrganizeModel {
    public let hub: ChannelHub
    public var section: OrgSection = .sources
    public var drafts: [OrgRule] = []
    public internal(set) var state: Load<OrgState> = .idle
    public internal(set) var plan: Load<OrgPlan> = .idle
    public internal(set) var excluded: Set<String> = []
    public internal(set) var junk: Load<OrgJunk> = .idle
    public internal(set) var picks = ToolSelection()
    public internal(set) var issues: [OrgIssue] = []
    public internal(set) var pending: OrgTicket?
    public internal(set) var busy = false
    public internal(set) var notice: ToolNotice?
    public let outcome = DiskOutcome()
    @ObservationIgnored var stateGeneration = 0
    @ObservationIgnored var planGeneration = 0
    @ObservationIgnored var junkGeneration = 0

    public init(hub: ChannelHub) {
        self.hub = hub
    }

    public var rulesDirty: Bool { state.value.map { $0.rules != drafts } ?? false }
    public var rulesValid: Bool { drafts.allSatisfy(OrgSpec.valid) }

    public func open() async {
        guard state.value == nil, !state.isLoading else { return }
        await load()
    }

    public func load() async {
        stateGeneration += 1
        let mine = stateGeneration
        if state.value == nil { state = .loading }
        let reply = await hub.call("ccm:organize-state", [])
        guard mine == stateGeneration else { return }
        switch reply {
        case .success(let v):
            if !apply(v) { fail(.failed("")) }
        case .failure(let e): fail(e)
        }
    }

    private func fail(_ e: ChannelError) {
        if state.value == nil { state = .failed(e) } else { notice = .channel(e) }
    }

    @discardableResult
    func apply(_ v: JSONValue) -> Bool {
        guard let next = OrgSpec.parseState(v) else { return false }
        stateGeneration += 1
        let before = state.value
        if before?.rules != next.rules { drafts = next.rules }
        if let before, before.source != next.source || before.mode != next.mode || before.kinds != next.kinds || before.rules != next.rules { dropPlan() }
        state = .ready(next)
        return true
    }

    func dropPlan() {
        planGeneration += 1
        plan = .idle
        excluded = []
        if case .run = pending { pending = nil }
    }

    func send(_ channel: String, _ arg: JSONValue) async -> JSONValue? {
        guard !busy else { return nil }
        busy = true
        notice = nil
        issues = []
        let reply = await hub.call(channel, [arg])
        busy = false
        switch reply {
        case .success(let v): return v
        case .failure(let e):
            notice = .channel(e)
            return nil
        }
    }

    public func patch(_ values: [String: JSONValue]) async {
        if let v = await send("ccm:organize-settings", .object(values)) { apply(v) }
    }

    public func addSource(_ kind: String) async {
        guard let v = await send("ccm:organize-add-source", .string(kind)) else { return }
        apply(v)
        if let reason = v["reason"]?.string { notice = .error(L.f("m7.org.sourceBad", OrgSpec.errorText(reason))) }
    }

    public func removeSource(_ path: String) async {
        guard state.value?.sources.contains(where: { $0.path == path }) == true else {
            notice = .listChanged
            return
        }
        if let v = await send("ccm:organize-remove-source", .string(path)) { apply(v) }
    }

    public func addRule() {
        guard !busy, drafts.count < OrgSpec.maxRules else { return }
        drafts.append(OrgRule(kind: "ext", value: "", folder: ""))
    }

    public func removeRule(_ index: Int) {
        guard !busy, drafts.indices.contains(index) else { return }
        drafts.remove(at: index)
    }

    public func saveRules() async {
        guard rulesDirty, rulesValid else { return }
        let rules = drafts.map { r in
            JSONValue.object([
                "kind": .string(r.kind), "value": .string(r.value.trimmingCharacters(in: .whitespacesAndNewlines)),
                "folder": .string(r.folder.trimmingCharacters(in: .whitespacesAndNewlines)),
            ])
        }
        await patch(["rules": .array(rules)])
    }
}
