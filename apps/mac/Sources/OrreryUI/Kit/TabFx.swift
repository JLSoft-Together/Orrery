import OrreryBridge

public struct TabFx: Equatable {
    public var status: SessionStatus?
    public var dropTarget: Bool

    public init(status: SessionStatus? = nil, dropTarget: Bool = false) {
        self.status = status
        self.dropTarget = dropTarget
    }
}

public enum TabFlash {
    public static let staticHoldSeconds = 1.0

    public static func shouldFlash(from old: SessionStatus?, to new: SessionStatus?) -> Bool {
        guard let new, new != old else { return false }
        return new == .waiting || new == .done || new == .error
    }
}
