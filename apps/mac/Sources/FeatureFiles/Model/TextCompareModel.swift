import Foundation
import Observation
import OrreryBridge

public enum TextSide: Sendable, Equatable {
    case left, right
}

public enum TextCompareState: Sendable, Equatable {
    case idle, working, identical
    case tooLarge(TextSide)
    case differs(DraftDiff)
}

@MainActor
@Observable
public final class TextCompareModel {
    public nonisolated static let maxBytes = 512 * 1024
    public nonisolated static let maxLines = 10_000

    public var left = "" { didSet { if left != oldValue { invalidate() } } }
    public var right = "" { didSet { if right != oldValue { invalidate() } } }
    public private(set) var state = TextCompareState.idle
    @ObservationIgnored private var token = 0

    public init() {}

    public nonisolated static func tooLarge(_ text: String) -> Bool {
        if text.utf8.count > maxBytes { return true }
        var breaks = 0
        for byte in text.utf8 where byte == 10 {
            breaks += 1
            if breaks > maxLines { return true }
        }
        return false
    }

    public func invalidate() {
        token += 1
        state = .idle
    }

    public func run() async {
        token += 1
        let mine = token
        let (a, b) = (left, right)
        state = .working
        let next = await Task.detached(priority: .userInitiated) { () -> TextCompareState in
            if Self.tooLarge(a) { return .tooLarge(.left) }
            if Self.tooLarge(b) { return .tooLarge(.right) }
            let diff = FileRules.draftDiff(disk: a, draft: b)
            return diff.identical ? .identical : .differs(diff)
        }.value
        guard mine == token else { return }
        state = next
    }
}
