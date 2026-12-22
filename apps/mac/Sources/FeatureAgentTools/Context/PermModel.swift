import Foundation
import Observation
import OrreryBridge

public struct PermData: Sendable, Equatable {
    public var root: String
    public var asks: [PermAsk]
    public var shared: PermRuleSet
    public var local: PermRuleSet

    static func ruleSet(_ v: JSONValue?) -> PermRuleSet {
        PermRuleSet(state: v?["state"]?.string ?? "none", allow: v?["allow"]?.texts ?? [], deny: v?["deny"]?.texts ?? [])
    }

    static func parse(_ v: JSONValue) -> PermData {
        let asks = (v["asks"]?.array ?? []).compactMap { a -> PermAsk? in
            guard let tool = a["tool"]?.string else { return nil }
            return PermAsk(at: a["at"]?.string ?? "", tool: tool, rules: a["rules"]?.texts ?? [], prefix: a["prefix"]?.string)
        }
        return PermData(root: v["root"]?.string ?? "", asks: asks, shared: ruleSet(v["shared"]), local: ruleSet(v["local"]))
    }
}

@MainActor
@Observable
public final class PermModel {
    public let root: String
    public private(set) var data: ToolState<PermData> = .loading
    public private(set) var custom: [String] = []
    public private(set) var picked: Set<String> = []
    public var input = ""
    public private(set) var inputError: String?
    public private(set) var writing = false
    public private(set) var fail: ToolFail?
    public private(set) var added: Int?
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var seq = 0

    public init(root: String, hub: ChannelHub) {
        self.root = root
        self.hub = hub
    }

    public var advice: [PermAdvice] {
        guard let d = data.value else { return [] }
        return PermRules.advise(d.asks, shared: d.shared, local: d.local)
    }

    public var chosen: [String] {
        var out: [String] = []
        for a in advice where a.tickable && picked.contains(a.id) {
            if let r = a.rule, !out.contains(r) { out.append(r) }
        }
        for c in custom where picked.contains(c) && !out.contains(c) { out.append(c) }
        return Array(out.prefix(PermRules.maxPerWrite))
    }

    public var file: String { "\(data.value?.root ?? root)/.claude/settings.local.json" }

    public func load() async {
        seq += 1
        let mine = seq
        if data.value == nil { data = .loading }
        let reply = await hub.call("ccm:perm-read", [.string(root)])
        guard mine == seq else { return }
        data = .from(reply, PermData.parse)
    }

    public func toggle(_ id: String) {
        if picked.remove(id) == nil { picked.insert(id) }
    }

    public func addCustom() {
        guard let r = PermRules.parse(input) else {
            inputError = "m9.perm.invalid"
            return
        }
        guard !PermRules.isRisky(r.text) else {
            inputError = "m9.perm.riskyRule"
            return
        }
        inputError = nil
        if !custom.contains(r.text) { custom.append(r.text) }
        picked.insert(r.text)
        input = ""
    }

    public func apply() async {
        let rules = chosen
        guard !writing, !rules.isEmpty, let d = data.value else { return }
        writing = true
        fail = nil
        added = nil
        let target = d.root.isEmpty ? root : d.root
        let reply = await hub.call("ccm:perm-allow", [.object(["root": .string(target), "rules": .array(rules.map { .string($0) })])])
        writing = false
        if let f = ToolFail.of(reply) {
            if !f.silent { fail = f }
            return
        }
        if case .success(let v) = reply { added = v["added"]?.array?.count ?? 0 }
        picked = []
        custom = []
        await load()
    }
}
