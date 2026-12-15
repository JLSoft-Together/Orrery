import Foundation
@preconcurrency import OrreryFFI

public enum IpcPage {
    public static let main = "main"
}

public enum IpcReply {
    public static func argsJSON(_ args: [JSONValue]) -> String {
        JSONValue.array(args).jsonText
    }

    public static func parse(_ text: String) -> JSONValue {
        JSONValue.parse(text) ?? .null
    }

    public static func error(_ error: any Error) -> ChannelError {
        if let e = error as? OrreryError, case .Unavailable(let reason) = e { return ChannelError.from(text: reason) }
        return .failed(String(describing: error))
    }
}

public struct FfiChannels: Channels {
    private let slot: CoreSlot
    private let page: String

    public init(slot: CoreSlot, page: String = IpcPage.main) {
        self.slot = slot
        self.page = page
    }

    public func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        guard let host = await slot.wait() else { return .failure(.offline) }
        let page = page
        let json = IpcReply.argsJSON(args)
        return await Task.detached(priority: .userInitiated) { () -> Result<JSONValue, ChannelError> in
            do {
                return .success(IpcReply.parse(try host.handle.ipcDispatch(page: page, channel: channel, argsJson: json)))
            } catch {
                return .failure(IpcReply.error(error))
            }
        }.value
    }
}

public struct FfiNoticeReply: Sendable {
    private let slot: CoreSlot

    public init(slot: CoreSlot) {
        self.slot = slot
    }

    public func send(paneKey: String, itemId: String, stamp: String, text: String) async -> Bool {
        guard let host = await slot.wait() else { return false }
        return await Task.detached(priority: .userInitiated) {
            (try? host.handle.noticeReply(paneKey: paneKey, itemId: itemId, stamp: stamp, text: text)) != nil
        }.value
    }
}
