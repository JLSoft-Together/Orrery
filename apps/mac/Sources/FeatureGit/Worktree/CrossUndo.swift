import Foundation
import Observation

public struct CrossUndoKey: Sendable, Hashable {
    public var dir: String
    public var path: String
}

public struct CrossUndo: Sendable, Equatable {
    public var token: String
    public var deletes: Bool
}

@MainActor
@Observable
public final class CrossUndoStore {
    public static let shared = CrossUndoStore()

    public var undos: [CrossUndoKey: CrossUndo] = [:]

    public init() {}
}
