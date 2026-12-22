import Foundation
import Observation
@preconcurrency import OrreryFFI

public enum ChannelError: Error, Sendable, Equatable {
    case offline
    case notPorted(String)
    case failed(String)
    case api(AppError)

    public static func from(text: String) -> ChannelError {
        if text.hasPrefix("not ported: ") { return .notPorted(String(text.dropFirst("not ported: ".count))) }
        return .failed(text)
    }

    public var key: String {
        switch self {
        case .offline: "chan.offline"
        case .notPorted: "chan.notPorted"
        case .failed: "chan.failed"
        case .api(let e): e.key
        }
    }

    public var detail: String {
        switch self {
        case .offline: ""
        case .notPorted(let c): c
        case .failed(let e): e.split(separator: "\n").prefix(3).joined(separator: " ")
        case .api(let e):
            if case .failed(let d) = e { d ?? "" } else { "" }
        }
    }
}

public protocol Channels: Sendable {
    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError>
    func call(_ channel: String, _ args: [JSONValue], cancel: CancelToken?) async -> Result<JSONValue, ChannelError>
}

public extension Channels {
    func call(_ channel: String, _ args: [JSONValue], cancel: CancelToken?) async -> Result<JSONValue, ChannelError> {
        await call(channel, args)
    }
}

public struct OfflineChannels: Channels {
    public init() {}

    public func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        .failure(.offline)
    }
}

public struct MissingChannels: Channels {
    public static let request = "ffi-swift CoreHandle::ipc_dispatch(page, channel, args_json)"

    public init() {}

    public func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        .failure(.notPorted(channel))
    }
}

public final class FakeChannels: Channels, @unchecked Sendable {
    private let lock = NSLock()
    private var replies: [String: Result<JSONValue, ChannelError>] = [:]
    private var log: [(String, [JSONValue])] = []

    public init(_ replies: [String: JSONValue] = [:]) {
        self.replies = replies.mapValues { .success($0) }
    }

    public func set(_ channel: String, _ reply: JSONValue) {
        lock.withLock { replies[channel] = .success(reply) }
    }

    public func fail(_ channel: String, _ error: ChannelError) {
        lock.withLock { replies[channel] = .failure(error) }
    }

    public var calls: [(String, [JSONValue])] { lock.withLock { log } }

    public func called(_ channel: String) -> Int {
        lock.withLock { log.filter { $0.0 == channel }.count }
    }

    public func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        lock.withLock {
            log.append((channel, args))
            return replies[channel] ?? .failure(.notPorted(channel))
        }
    }
}

public enum Load<T: Sendable>: Sendable {
    case idle, loading
    case ready(T)
    case failed(ChannelError)

    public var value: T? {
        if case .ready(let v) = self { return v }
        return nil
    }

    public var isLoading: Bool {
        if case .loading = self { return true }
        return false
    }

    public var error: ChannelError? {
        if case .failed(let e) = self { return e }
        return nil
    }

    public static func from(_ reply: Result<JSONValue, ChannelError>, _ parse: (JSONValue) -> T) -> Load<T> {
        switch reply {
        case .success(let v): .ready(parse(v))
        case .failure(let e): .failed(e)
        }
    }
}

public struct ChannelEvent: Sendable, Equatable {
    public var name: String
    public var payload: JSONValue

    public init(name: String, payload: JSONValue) {
        self.name = name
        self.payload = payload
    }
}

@MainActor
@Observable
public final class ChannelHub {
    public var channels: any Channels
    public private(set) var lastEvent: ChannelEvent?
    public private(set) var eventCount = 0
    @ObservationIgnored private var listeners: [UUID: (ChannelEvent) -> Void] = [:]

    var listenerCount: Int { listeners.count }

    public init(channels: any Channels = OfflineChannels()) {
        self.channels = channels
    }

    public func call(_ channel: String, _ args: [JSONValue] = []) async -> Result<JSONValue, ChannelError> {
        await channels.call(channel, args)
    }

    public func emit(_ event: ChannelEvent) {
        lastEvent = ChannelEventBridge.setupEvents.contains(event.name) ? ChannelEvent(name: event.name, payload: .null) : event
        eventCount += 1
        for l in listeners.values { l(event) }
    }

    @discardableResult
    public func listen(_ handler: @escaping (ChannelEvent) -> Void) -> UUID {
        let id = UUID()
        listeners[id] = handler
        return id
    }

    public func unlisten(_ id: UUID) {
        listeners[id] = nil
    }
}

public extension JSONValue {
    var number: Double? {
        if case .number(let n) = self { return n }
        return nil
    }

    var int: Int? { number.map { Int($0) } }

    var bool: Bool? {
        if case .bool(let b) = self { return b }
        return nil
    }

    var array: [JSONValue]? {
        if case .array(let a) = self { return a }
        return nil
    }

    static func parse(_ text: String) -> JSONValue? {
        guard let data = text.data(using: .utf8) else { return nil }
        return try? JSONDecoder().decode(JSONValue.self, from: data)
    }

    var jsonText: String {
        guard let data = try? JSONEncoder().encode(self) else { return "null" }
        return String(decoding: data, as: UTF8.self)
    }
}
