import Foundation
import os

public enum PaneTarget: Sendable, Hashable {
    case session(SessionRef)
    case tab(String)
}

public enum PaneInputResult: Sendable, Equatable {
    case pasted
    case logged
    case unavailable
}

public protocol PaneInput: Sendable {
    func insert(_ text: String, into target: PaneTarget) async -> PaneInputResult
}

public struct LoggingPaneInput: PaneInput {
    static let log = Logger(subsystem: "dev.ccm.orrery", category: "pane-input")

    public init() {}

    public func insert(_ text: String, into target: PaneTarget) async -> PaneInputResult {
        Self.log.info("pane input stub \(String(describing: target), privacy: .public) chars=\(text.count)")
        return .logged
    }
}

public actor RecordingPaneInput: PaneInput {
    public private(set) var sent: [(PaneTarget, String)] = []
    let result: PaneInputResult

    public init(result: PaneInputResult = .pasted) {
        self.result = result
    }

    public func insert(_ text: String, into target: PaneTarget) async -> PaneInputResult {
        sent.append((target, text))
        return result
    }

    public var count: Int { sent.count }
}
