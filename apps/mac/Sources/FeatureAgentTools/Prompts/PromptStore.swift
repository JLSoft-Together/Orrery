import Foundation
import Observation
import OrreryBridge

public enum PromptSource: Sendable, Equatable {
    case local, core
}

@MainActor
@Observable
public final class PromptStore {
    public static let defaultsKey = "ccm.mac.prompts.v1"
    public private(set) var items: [Prompt] = []
    public private(set) var source: PromptSource = .local
    public private(set) var channelError: ChannelError?
    public private(set) var loading = false
    @ObservationIgnored private let defaults: UserDefaults
    @ObservationIgnored private let hub: ChannelHub?

    public init(defaults: UserDefaults = .standard, hub: ChannelHub? = nil) {
        self.defaults = defaults
        self.hub = hub
        items = Self.readLocal(defaults)
    }

    static func readLocal(_ defaults: UserDefaults) -> [Prompt] {
        guard let data = defaults.data(forKey: defaultsKey), let list = try? JSONDecoder().decode([Prompt].self, from: data) else { return [] }
        return Array(list.prefix(PromptRules.maxItems))
    }

    private func writeLocal() {
        if let data = try? JSONEncoder().encode(items) { defaults.set(data, forKey: Self.defaultsKey) }
    }

    static func parse(_ reply: JSONValue) -> [Prompt] {
        guard case .array(let list)? = reply["items"] else { return [] }
        return list.compactMap { v -> Prompt? in
            guard let id = v["id"]?.string, let title = v["title"]?.string, let body = v["body"]?.string else { return nil }
            var updated = 0.0
            if case .number(let n)? = v["updatedAt"] { updated = n }
            return Prompt(id: id, title: title, body: body, scope: v["scope"]?.string ?? PromptRules.scopeAll, updatedAt: updated)
        }
    }

    public func load() async {
        guard let hub else {
            source = .local
            return
        }
        loading = true
        let reply = await hub.call("ccm:prompts-get")
        loading = false
        switch reply {
        case .success(let v):
            source = .core
            channelError = nil
            items = Self.parse(v)
        case .failure(let e):
            source = .local
            items = Self.readLocal(defaults)
            if case .notPorted = e { channelError = nil } else { channelError = e }
        }
    }

    public func prompts(cwd: String?, query: String = "") -> [Prompt] {
        PromptRules.visible(items, query: query, cwd: cwd)
    }

    @discardableResult
    public func save(_ draft: PromptDraft, id: String? = nil) async -> PromptError? {
        if let e = PromptRules.fits(draft) { return e }
        let d = PromptRules.clean(draft)
        if id == nil, items.count >= PromptRules.maxItems { return .tooMany }
        if let id, !items.contains(where: { $0.id == id }) { return .notFound }
        if source == .core, let hub {
            var item: [String: JSONValue] = ["title": .string(d.title), "body": .string(d.body), "scope": .string(d.scope)]
            if let id { item["id"] = .string(id) }
            let reply = await hub.call("ccm:prompts-set", [.object(["op": .string("upsert"), "item": .object(item)])])
            guard case .success = reply else { return .io }
            await load()
            return nil
        }
        let now = (Date().timeIntervalSince1970 * 1000).rounded()
        if let id, let i = items.firstIndex(where: { $0.id == id }) {
            items[i].title = d.title
            items[i].body = d.body
            items[i].scope = d.scope
            items[i].updatedAt = now
        } else {
            items.append(Prompt(id: UUID().uuidString.lowercased(), title: d.title, body: d.body, scope: d.scope, updatedAt: now))
        }
        writeLocal()
        return nil
    }

    @discardableResult
    public func delete(_ id: String) async -> PromptError? {
        guard items.contains(where: { $0.id == id }) else { return .notFound }
        if source == .core, let hub {
            let reply = await hub.call("ccm:prompts-set", [.object(["op": .string("delete"), "id": .string(id)])])
            guard case .success = reply else { return .io }
            await load()
            return nil
        }
        items.removeAll { $0.id == id }
        writeLocal()
        return nil
    }
}
