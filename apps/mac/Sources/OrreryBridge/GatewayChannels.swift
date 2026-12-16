import Foundation
@preconcurrency import OrreryFFI

public struct GatewayChannels: Channels {
    private let base: any Channels
    private let domains: [ApiDomain]

    public init(base: any Channels, domains: [ApiDomain]) {
        self.base = base
        self.domains = domains
    }

    public func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        guard let domain = domains.first(where: { $0.channelNames.contains(channel) }) else { return await base.call(channel, args) }
        do {
            return .success(try await domain.call(channel, args))
        } catch {
            return .failure(Self.channelError(error, channel: channel))
        }
    }

    public func call(_ channel: String, _ args: [JSONValue], cancel: CancelToken?) async -> Result<JSONValue, ChannelError> {
        await call(channel, args)
    }

    static func channelError(_ error: AppError, channel: String) -> ChannelError {
        switch error {
        case .notFound: .notPorted(channel)
        case .failed(let text) where text == "offline": .offline
        default: .api(error)
        }
    }
}
