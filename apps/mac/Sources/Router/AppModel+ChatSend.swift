import Foundation
import OrreryBridge
import FeatureWorkspace

public struct ChatTarget: Sendable, Equatable {
    public let paneKey: String
    public let itemId: String
    public let stamp: String

    static func idle(_ t: TerminalSession, paneKey: String) -> ChatTarget? {
        guard t.status == .idle, let since = t.statusSince, !since.isEmpty else { return nil }
        return ChatTarget(paneKey: paneKey, itemId: "idle:\(t.id)", stamp: "idle|\(since)")
    }
}

public typealias ChatReply = @MainActor (ChatTarget, String) async -> String?

extension AppModel {
    func chatBlock(_ ref: SessionRef) -> ChatBlock? {
        guard ref.isLocal else { return .remote }
        guard let t = session(ref), !t.isEnded else { return .ended }
        guard acceptsInput(ref), !isExternal(ref) else { return .external }
        return t.status == .idle || t.status == .waiting ? nil : .busy
    }

    func chatTarget(_ ref: SessionRef) async -> ChatTarget? {
        guard let t = session(ref) else { return nil }
        if t.status == .waiting {
            guard let item = noticeTarget(for: ref), let key = item.paneKey else { return nil }
            return ChatTarget(paneKey: key, itemId: item.id, stamp: item.stamp)
        }
        guard let pid = inputPid(ref), let owner = await terminals.hub?.ownerOf(pid) else { return nil }
        return ChatTarget.idle(t, paneKey: owner)
    }

    func sendChat(_ text: String, to ref: SessionRef) async -> ChatSendResult {
        guard chatBlock(ref) == nil else { return .changed }
        guard text.count <= ChatSendResult.maxLength else { return .tooLong }
        guard let chatReply, let target = await chatTarget(ref) else { return .gone }
        return ChatSendResult.of(refusal: await chatReply(target, text))
    }
}
