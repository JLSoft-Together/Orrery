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

public struct PushFiles: Sendable, Equatable {
    public static let channel = "ccm:remote-push-setup"
    public var googleServices: String
    public var serviceAccount: String

    public init(googleServices: String, serviceAccount: String) {
        self.googleServices = googleServices
        self.serviceAccount = serviceAccount
    }

    public init?(_ channel: String, _ args: [JSONValue]) {
        guard channel == Self.channel, let gs = args.first?["googleServicesPath"]?.string, let sa = args.first?["serviceAccountPath"]?.string else { return nil }
        self.init(googleServices: gs, serviceAccount: sa)
    }

    public var args: [JSONValue] {
        [.object(["googleServicesPath": .string(googleServices), "serviceAccountPath": .string(serviceAccount)])]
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
        let files = PushFiles(channel, args)
        let json = files == nil ? IpcReply.argsJSON(args) : ""
        return await withCheckedContinuation { done in
            DispatchQueue.global(qos: .userInitiated).async {
                do {
                    let reply = if let files {
                        try host.handle.pushSetupFiles(page: page, googleServices: files.googleServices, serviceAccount: files.serviceAccount)
                    } else {
                        try host.handle.ipcDispatchCancel(page: page, channel: channel, argsJson: json, cancel: cancel)
                    }
                    done.resume(returning: .success(IpcReply.parse(reply)))
                } catch {
                    done.resume(returning: .failure(IpcReply.error(error)))
                }
            }
        }
    }
}

public struct FfiShellNotice: Sendable {
    private let slot: CoreSlot

    public init(slot: CoreSlot) {
        self.slot = slot
    }

    public func title(_ c: HubCommand) async -> String? {
        guard let host = await slot.wait() else { return nil }
        return await Task.detached(priority: .userInitiated) {
            OrreryFFI.shellNoticeTitle(core: host.handle, command: c.command, code: Int64(c.exitCode), ms: c.elapsedMs)
        }.value
    }
}

public struct FfiNoticeReply: Sendable {
    private let slot: CoreSlot

    public init(slot: CoreSlot) {
        self.slot = slot
    }

    public func send(paneKey: String, itemId: String, stamp: String, text: String) async -> Bool {
        await refusal(paneKey: paneKey, itemId: itemId, stamp: stamp, text: text) == nil
    }

    public func refusal(paneKey: String, itemId: String, stamp: String, text: String) async -> String? {
        guard let host = await slot.wait() else { return "offline" }
        return await Task.detached(priority: .userInitiated) { () -> String? in
            do {
                try host.handle.noticeReply(paneKey: paneKey, itemId: itemId, stamp: stamp, text: text)
                return nil
            } catch OrreryError.Unavailable(let reason) {
                return reason
            } catch {
                return "failed"
            }
        }.value
    }
}
