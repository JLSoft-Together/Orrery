import Foundation

public struct CoreOpError: Error, Sendable, Equatable {
    public var code: String
    public var detail: String?

    public init(_ code: String, _ detail: String? = nil) {
        self.code = code
        self.detail = detail
    }

    public var cancelled: Bool { code == "cancelled" }
}

public struct CoreRepo: Sendable {
    public let channels: any Channels
    public let cwd: String

    public init(channels: any Channels, cwd: String) {
        self.channels = channels
        self.cwd = cwd
    }

    public func call(_ channel: String, _ args: [JSONValue], ask: Bool = true) async -> Result<JSONValue, ChannelError> {
        let first = await channels.call(channel, args)
        guard Self.denied(first) else { return first }
        var open = await register()
        if !open, ask, case .success(.bool(true)) = await channels.call("ccm:request-access", [.string(cwd)]) {
            open = await register()
        }
        return open ? await channels.call(channel, args) : first
    }

    public func register() async -> Bool {
        guard case .success(let v) = await channels.call("ccm:log-refs", [.string(cwd)]) else { return false }
        return v["ok"]?.bool == true
    }

    static func denied(_ reply: Result<JSONValue, ChannelError>) -> Bool {
        guard case .success(let v) = reply else { return false }
        return v["ok"]?.bool == false && v["error"]?.string == "denied"
    }

    public static func settled(_ reply: Result<JSONValue, ChannelError>) -> Result<JSONValue, CoreOpError> {
        switch reply {
        case .success(let v):
            if v["ok"]?.bool == true { return .success(v) }
            let text = v["detail"]?.string?.trimmingCharacters(in: .whitespacesAndNewlines)
            return .failure(CoreOpError(v["error"]?.string ?? "failed", text?.isEmpty == false ? text : nil))
        case .failure:
            return .failure(CoreOpError("unavailable"))
        }
    }
}

public struct HubChannels: Channels {
    let hub: ChannelHub

    public init(_ hub: ChannelHub) {
        self.hub = hub
    }

    public func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        await hub.call(channel, args)
    }
}
