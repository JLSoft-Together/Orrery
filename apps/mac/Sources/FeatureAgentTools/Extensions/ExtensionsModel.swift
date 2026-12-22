import Foundation
import Observation
import OrreryBridge

@MainActor
@Observable
public final class ExtensionsModel {
    public let root: String
    public private(set) var status: ToolState<ExtStatus> = .loading
    public private(set) var mcp: ToolState<[McpServer]> = .loading
    public private(set) var hooks: ToolState<HookList> = .loading
    public private(set) var busy: String?
    public private(set) var fail: ToolFail?
    public var form = SourceForm()
    public var values: [String: String] = [:]
    public private(set) var openEntry: String?
    public private(set) var invalid: String?
    public private(set) var sourceInvalid: String?
    public private(set) var offers: PluginOffers?
    public private(set) var added = false
    public private(set) var ran: [String: HookRun] = [:]
    public private(set) var loginAsk: String?
    public var installScope = "user"
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var statusSeq = 0
    @ObservationIgnored private var mcpSeq = 0
    @ObservationIgnored private var hooksSeq = 0
    @ObservationIgnored private var epoch = 0

    public init(root: String, hub: ChannelHub) {
        self.root = root
        self.hub = hub
    }

    public func load() async {
        async let a: Void = loadHooks()
        async let b: Void = loadStatus()
        async let c: Void = loadMcp()
        _ = await (a, b, c)
    }

    public func loadStatus() async {
        statusSeq += 1
        let mine = statusSeq
        if status.value == nil { status = .loading }
        let reply = await hub.call("ccm:ext-status", [.string(root)])
        guard mine == statusSeq else { return }
        status = .from(reply, ExtStatus.parse)
    }

    public func loadMcp(fresh: Bool = false) async {
        mcpSeq += 1
        let mine = mcpSeq
        if mcp.value == nil || fresh { mcp = .loading }
        let reply = await hub.call("ccm:ext-mcp", [.string(root), .bool(fresh)])
        guard mine == mcpSeq else { return }
        mcp = .from(reply, McpServer.parse)
    }

    public func loadHooks() async {
        hooksSeq += 1
        let mine = hooksSeq
        if hooks.value == nil { hooks = .loading }
        let reply = await hub.call("ccm:hooks-list", [.string(root)])
        guard mine == hooksSeq else { return }
        hooks = .from(reply, HookList.parse)
    }

    private func perform(_ owner: String, _ channel: String, _ args: [JSONValue], secrets: [String] = []) async -> JSONValue? {
        guard busy == nil else { return nil }
        busy = owner
        fail = nil
        added = false
        let mine = epoch
        let reply = await hub.call(channel, args)
        busy = nil
        guard mine == epoch else { return nil }
        if var f = ToolFail.of(reply) {
            for secret in secrets where !secret.isEmpty { f.detail = f.detail.replacingOccurrences(of: secret, with: AgentMask.hidden) }
            if !f.silent { fail = f }
            return nil
        }
        if case .success(let v) = reply { return v }
        return nil
    }

    private var dirValue: JSONValue { .string(root) }

    public func install(_ entry: CatalogEntry) async {
        let req: JSONValue = .object(["id": .string(entry.id), "values": .object([:]), "scope": .string(installScope), "dir": dirValue])
        guard await perform(entry.id, "ccm:ext-install", [req]) != nil else { return await afterFailure() }
        await loadStatus()
        await loadMcp(fresh: true)
    }

    public func remove(_ plugin: InstalledPlugin) async {
        let req: JSONValue = .object(["kind": .string("plugin"), "name": .string(plugin.name), "scope": .string(plugin.scope), "dir": dirValue])
        guard await perform(plugin.key, "ccm:ext-remove", [req]) != nil else { return await afterFailure() }
        await loadStatus()
    }

    public func removeMcp(_ server: McpServer, scope: String) async {
        let req: JSONValue = .object(["kind": .string("mcp"), "name": .string(server.name), "scope": .string(scope), "dir": dirValue])
        guard await perform(server.name, "ccm:ext-remove", [req]) != nil else { return await afterFailure() }
        await loadMcp(fresh: true)
    }

    private func afterFailure() async {
        if fail != nil { await loadStatus() }
    }

    public func openForm(_ entry: McpEntry) {
        values = [:]
        invalid = nil
        openEntry = openEntry == entry.id ? nil : entry.id
    }

    public func install(_ entry: McpEntry) async {
        guard busy == nil else { return }
        invalid = entry.invalidField(values)
        guard invalid == nil else { return }
        let clean = entry.cleaned(values)
        let scope = entry.scopes.contains(installScope) ? installScope : entry.scopes.first ?? "user"
        let secrets = entry.fields.filter(\.secret).compactMap { clean[$0.key] }
        values = [:]
        let req: JSONValue = .object(["id": .string(entry.id), "values": .object(clean.mapValues(JSONValue.string)), "scope": .string(scope), "dir": dirValue])
        guard await perform(entry.id, "ccm:ext-install", [req], secrets: secrets) != nil else { return await afterFailure() }
        openEntry = nil
        added = true
        await loadMcp(fresh: true)
    }

    public func addSource() async {
        guard busy == nil else { return }
        sourceInvalid = form.invalid
        guard let req = form.request(scope: installScope, dir: root) else { return }
        let sent = form
        form.header = ""
        offers = nil
        guard let reply = await perform("source", "ccm:ext-source", [req], secrets: sent.secrets) else { return await afterFailure() }
        added = true
        if sent.kind == .marketplace { offers = PluginOffers.parse(reply) }
        await loadStatus()
        if sent.kind == .mcp { await loadMcp(fresh: true) }
    }

    public func installOffered(_ plugin: OfferedPlugin) async {
        var one = SourceForm()
        one.kind = .plugin
        one.plugin = plugin.id
        guard let req = one.request(scope: installScope, dir: root) else { return }
        guard await perform(plugin.id, "ccm:ext-source", [req]) != nil else { return await afterFailure() }
        added = true
        await loadStatus()
    }

    public func closing() {
        epoch += 1
        dropSecrets()
        loginAsk = nil
        offers = nil
        fail = nil
        added = false
    }

    public func dropSecrets() {
        values = [:]
        form.header = ""
        openEntry = nil
        invalid = nil
        sourceInvalid = nil
    }

    public func askLogin(_ name: String) {
        if McpServer.loginName(name), busy == nil { loginAsk = name }
    }

    public func cancelLogin() {
        loginAsk = nil
    }

    public func confirmLogin() async {
        guard let name = loginAsk else { return }
        loginAsk = nil
        guard await perform(name, "ccm:ext-login", [.string(name), dirValue]) != nil else { return }
        await loadMcp(fresh: true)
    }

    public func toggle(_ hook: HookRow) async {
        guard hook.toggleable else { return }
        let req: JSONValue = .object(["id": .string(hook.id), "on": .bool(!hook.enabled), "dir": dirValue])
        let done = await perform(hook.id, "ccm:hooks-toggle", [req]) != nil
        if done || fail != nil { await loadHooks() }
    }

    public func test(_ hook: HookRow) async {
        guard hook.testable else { return }
        ran[hook.id] = nil
        let req: JSONValue = .object(["id": .string(hook.id), "dir": dirValue])
        guard let v = await perform(hook.id, "ccm:hooks-test", [req]) else { return }
        ran[hook.id] = HookRun.parse(v)
    }
}
