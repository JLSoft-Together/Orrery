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
        if let e = error as? OrreryError {
            switch e {
            case .Api(let code, let detail): return .api(AppError(code: code, detail: detail))
            case .Unavailable(let reason): return ChannelError.from(text: reason)
            default: break
            }
        }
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
        await call(channel, args, cancel: nil)
    }

    public func call(_ channel: String, _ args: [JSONValue], cancel: CancelToken?) async -> Result<JSONValue, ChannelError> {
        guard let host = await slot.wait() else { return .failure(.offline) }
        let page = page
        let json = IpcReply.argsJSON(args)
        return await withCheckedContinuation { done in
            DispatchQueue.global(qos: .userInitiated).async {
                do {
                    done.resume(returning: .success(IpcReply.parse(try host.handle.ipcDispatchCancel(page: page, channel: channel, argsJson: json, cancel: cancel))))
                } catch {
                    done.resume(returning: .failure(IpcReply.error(error)))
                }
            }
        }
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
