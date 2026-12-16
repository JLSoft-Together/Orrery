import Foundation
@preconcurrency import OrreryFFI

public struct WsFold: Equatable, Sendable {
    public let tree: WsTree
    public let locked: Set<String>
    public let foldedKeys: Set<String>
    public let shut: Set<String>
}

extension WsTree {
    public var hasFolded: Bool { frames.contains { $0.folded } }

    public func folding(width: Double, height: Double, stripWidth: Double, stripHeight: Double) -> WsFold? {
        guard let r = OrreryFFI.wsLayoutFold(tree: json, w: width, h: height, stripW: stripWidth, stripH: stripHeight) else { return nil }
        return WsFold(tree: WsTree(json: r.tree), locked: Set(r.locked), foldedKeys: Set(r.foldedKeys), shut: Set(r.shut))
    }
}
