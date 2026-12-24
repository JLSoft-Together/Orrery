import Foundation
import OrreryBridge

public typealias ChatSend = @MainActor (String) async -> ChatSendResult

public enum ChatBlock: String, Sendable, Equatable, CaseIterable {
    case remote, external, ended, busy

    public var key: String { "chat.block.\(rawValue)" }
    public var locksField: Bool { self != .busy }
}

public enum ChatSendResult: String, Sendable, Equatable, CaseIterable {
    case sent, changed, gone, busy, draft, tooLong, textOnly, failed

    public static let maxLength = 2_000

    public static func of(refusal: String?) -> ChatSendResult {
        guard let refusal else { return .sent }
        return switch refusal {
        case "changed": .changed
        case "gone", "offline": .gone
        case "busy": .busy
        case "draft": .draft
        case "too-long": .tooLong
        case "text-only": .textOnly
        default: .failed
        }
    }

    public var clearsDraft: Bool { self == .sent || self == .textOnly }
    public var noteKey: String? { self == .sent ? nil : "chat.send.\(rawValue)" }
}

@MainActor
final class ChatDrafts {
    static let shared = ChatDrafts()
    private var texts: [SessionRef: String] = [:]

    func text(_ ref: SessionRef?) -> String { ref.flatMap { texts[$0] } ?? "" }

    func set(_ text: String, for ref: SessionRef?) {
        guard let ref else { return }
        texts[ref] = text.isEmpty ? nil : text
    }
}
