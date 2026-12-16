import Foundation

public actor ApiDomain {
    private final class Flight {
        let id = UUID()
        var task: Task<Void, Never>?
        var waiters: [UUID: CheckedContinuation<Result<JSONValue, AppError>, Never>] = [:]
    }

    public nonisolated let name: String
    private let channels: [String: ApiChannel]
    private let transport: any Channels
    private var flights: [String: Flight] = [:]

    public init(name: String, channels: [ApiChannel], transport: any Channels) {
        self.name = name
        self.channels = Dictionary(channels.map { ($0.name, $0) }, uniquingKeysWith: { a, _ in a })
        self.transport = transport
    }

    public nonisolated var channelNames: [String] { channels.keys.sorted() }

    public var inflightCount: Int { flights.count }

    public func call(_ channel: String, _ args: [JSONValue] = []) async throws(AppError) -> JSONValue {
        guard let spec = channels[channel] else { throw .invalid }
        if Task.isCancelled { throw .cancelled }
        let waiter = UUID()
        let key = spec.coalesce ? channel + "\u{1}" + IpcReply.argsJSON(args) : waiter.uuidString
        let result = await withTaskCancellationHandler {
            await withCheckedContinuation { (cont: CheckedContinuation<Result<JSONValue, AppError>, Never>) in
                join(key: key, waiter: waiter, cont: cont, channel: channel, args: args)
            }
        } onCancel: {
            Task { await self.leave(key: key, waiter: waiter) }
        }
        return try result.get()
    }

    private func join(key: String, waiter: UUID, cont: CheckedContinuation<Result<JSONValue, AppError>, Never>, channel: String, args: [JSONValue]) {
        if Task.isCancelled {
            cont.resume(returning: .failure(.cancelled))
            return
        }
        if let flight = flights[key] {
            flight.waiters[waiter] = cont
            return
        }
        let flight = Flight()
        flight.waiters[waiter] = cont
        flights[key] = flight
        let transport = transport
        let id = flight.id
        flight.task = Task { [weak self] in
            let reply = await CancelScope.run { token in await transport.call(channel, args, cancel: token) }
            let mapped: Result<JSONValue, AppError>
            switch reply {
            case .success(let v): mapped = .success(v)
            case .failure(let e): mapped = .failure(AppError(channel: e))
            }
            await self?.finish(key: key, id: id, result: Task.isCancelled ? .failure(.cancelled) : mapped)
        }
    }

    private func leave(key: String, waiter: UUID) {
        guard let flight = flights[key], let cont = flight.waiters.removeValue(forKey: waiter) else { return }
        cont.resume(returning: .failure(.cancelled))
        if flight.waiters.isEmpty {
            flight.task?.cancel()
            flights[key] = nil
        }
    }

    private func finish(key: String, id: UUID, result: Result<JSONValue, AppError>) {
        guard let flight = flights[key], flight.id == id else { return }
        flights[key] = nil
        let all = flight.waiters
        flight.waiters = [:]
        for cont in all.values { cont.resume(returning: result) }
    }
}

public struct ApiGateway: Sendable {
    public let shell: ApiDomain
    public let layouts: ApiDomain
    public let cmdhist: ApiDomain
    public let prompts: ApiDomain
    public let restore: ApiDomain
    public let agentStatus: ApiDomain
    public let bridge: ApiDomain
    public let claudeHooks: ApiDomain

    public init(transport: any Channels) {
        shell = ApiDomain(name: "shell", channels: ApiCatalog.shell, transport: transport)
        layouts = ApiDomain(name: "layouts", channels: ApiCatalog.layouts, transport: transport)
        cmdhist = ApiDomain(name: "cmdhist", channels: ApiCatalog.cmdhist, transport: transport)
        prompts = ApiDomain(name: "prompts", channels: ApiCatalog.prompts, transport: transport)
        restore = ApiDomain(name: "restore", channels: ApiCatalog.restore, transport: transport)
        agentStatus = ApiDomain(name: "agentStatus", channels: ApiCatalog.agentStatus, transport: transport)
        bridge = ApiDomain(name: "bridge", channels: ApiCatalog.bridge, transport: transport)
        claudeHooks = ApiDomain(name: "claudeHooks", channels: ApiCatalog.claudeHooks, transport: transport)
    }

    public var domains: [ApiDomain] { [shell, layouts, cmdhist, prompts, restore, agentStatus, bridge, claudeHooks] }

    public func domain(of channel: String) -> ApiDomain? {
        domains.first { $0.channelNames.contains(channel) }
    }

    public func call(_ channel: String, _ args: [JSONValue] = []) async throws(AppError) -> JSONValue {
        guard let d = domain(of: channel) else { throw .notFound }
        return try await d.call(channel, args)
    }
}
