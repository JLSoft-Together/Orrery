import Foundation
@preconcurrency import OrreryFFI

public typealias WsBox = OrreryFFI.WsBoxDto
public typealias WsDivider = OrreryFFI.WsDividerDto
public typealias WsGeom = OrreryFFI.WsGeomDto
public typealias WsFrame = OrreryFFI.WsFrameDto
public typealias WsPair = OrreryFFI.WsPairDto

public enum WsEdge: String, Sendable, CaseIterable {
    case left, right, top, bottom
}

public enum WsDir: String, Sendable {
    case left, right, up, down
}

public enum WsPreset: String, Sendable, CaseIterable {
    case one, cols2, cols3, grid2, mainCol, topTwo
}

public struct WsTree: Equatable, Sendable {
    public let json: String
    public let leaves: [String]
    public let geom: WsGeom?
    public let frames: [WsFrame]

    public init(json: String) {
        self.json = json
        leaves = OrreryFFI.wsLayoutLeaves(tree: json)
        geom = OrreryFFI.wsLayoutGeom(tree: json)
        frames = OrreryFFI.wsLayoutFrames(tree: json)
    }

    public static func leaf(_ key: String) -> WsTree { WsTree(json: OrreryFFI.wsLayoutLeaf(key: key)) }

    public static func preset(_ preset: WsPreset, keys: [String], focus: String?) -> WsTree? {
        OrreryFFI.wsLayoutPreset(name: preset.rawValue, keys: keys, focus: focus).map(WsTree.init)
    }

    public static func == (a: WsTree, b: WsTree) -> Bool { a.json == b.json }

    public var isValid: Bool { geom != nil }
    public var presetAllowed: Bool { OrreryFFI.wsLayoutPresetAllowed(tree: json) }
    public var evened: WsTree { WsTree(json: OrreryFFI.wsLayoutEven(tree: json)) }

    public func fits(width: Double, height: Double) -> Bool { OrreryFFI.wsLayoutFits(tree: json, w: width, h: height) }

    public func splitting(_ target: String, adding key: String, row: Bool) -> WsTree {
        WsTree(json: OrreryFFI.wsLayoutSplit(tree: json, target: target, added: key, row: row))
    }

    public func removing(_ key: String) -> WsTree? {
        OrreryFFI.wsLayoutRemove(tree: json, target: key).map(WsTree.init)
    }

    public func moving(_ src: String, onto target: String, edge: WsEdge) -> WsTree {
        WsTree(json: OrreryFFI.wsLayoutMove(tree: json, src: src, target: target, edge: edge.rawValue))
    }

    public func swapping(_ a: String, _ b: String) -> WsTree {
        WsTree(json: OrreryFFI.wsLayoutSwap(tree: json, a: a, b: b))
    }

    public func setting(ratio: Double, at path: String) -> WsTree {
        WsTree(json: OrreryFFI.wsLayoutSetRatio(tree: json, path: path, ratio: ratio))
    }

    public func renaming(_ map: [String: String]) -> WsTree {
        let pairs = map.map { WsKeyPairDto(key: $0.key, value: $0.value) }
        return WsTree(json: OrreryFFI.wsLayoutRename(tree: json, pairs: pairs))
    }

    public func settled(projects: [String: String]) -> WsTree {
        let pairs = projects.map { WsKeyPairDto(key: $0.key, value: $0.value) }
        return WsTree(json: OrreryFFI.wsLayoutSettle(tree: json, projects: pairs))
    }

    public func setting(frame project: String, name: String?, tone: Double?, folded: Bool) -> WsTree {
        WsTree(json: OrreryFFI.wsLayoutSetFrame(tree: json, project: project, name: name, tone: tone, folded: folded))
    }

    public func neighbor(of key: String, _ dir: WsDir) -> String? {
        OrreryFFI.wsLayoutNeighbor(tree: json, from: key, dir: dir.rawValue)
    }

    public func box(_ key: String) -> WsBox? { geom?.panes.first { $0.key == key } }
}

public enum WsSnap {
    public static func snap(_ ratio: Double, span: Double) -> Double { OrreryFFI.wsSnap(ratio: ratio, spanPx: span) }
    public static func isStop(_ ratio: Double) -> Bool { OrreryFFI.wsSnapped(ratio: ratio) }
    public static func label(_ ratio: Double) -> String { OrreryFFI.wsRatioLabel(ratio: ratio) }
    public static func clamp(_ ratio: Double) -> Double { OrreryFFI.wsRatioClamp(ratio: ratio) }
}

public enum WsStage {
    public static func mode(_ raw: String?) -> String { OrreryFFI.wsStageMode(raw: raw) }
    public static func count(_ raw: String?) -> Int { Int(OrreryFFI.wsStageCount(raw: raw)) }
    public static func pair(_ raw: String?) -> WsPair { OrreryFFI.wsStagePair(raw: raw) }

    public static func follow(_ pair: WsPair, active: String?) -> WsPair {
        OrreryFFI.wsStageFollow(left: pair.left, right: pair.right, active: active)
    }

    public static func openBeside(_ pair: WsPair, key: String, active: String?) -> WsPair {
        OrreryFFI.wsStageOpenBeside(left: pair.left, right: pair.right, key: key, active: active)
    }

    public static func keys(_ pair: WsPair, count: Int, active: String?, keys: [String], recent: [String]) -> [String] {
        OrreryFFI.wsStageKeys(left: pair.left, right: pair.right, count: UInt8(clamping: count), active: active, keys: keys, recent: recent)
    }

    public static func boxes(_ keys: [String]) -> [WsBox] { OrreryFFI.wsStageBoxes(keys: keys) }
    public static func seg(mode: String, shown: Int) -> String { OrreryFFI.wsStageSeg(mode: mode, shown: UInt32(clamping: shown)) }
}
