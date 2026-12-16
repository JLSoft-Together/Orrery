import CoreGraphics
import Foundation
@preconcurrency import OrreryFFI

public typealias WsPreview = OrreryFFI.WsPreviewDto
public typealias WsDrop = OrreryFFI.WsDropDto
public typealias WsDragState = OrreryFFI.WsDragStateDto
public typealias WsTile = OrreryFFI.WsTileDto
public typealias WsFit = OrreryFFI.WsFitDto

public enum WsDragKind: String, Sendable {
    case pane, tab, group
}

public final class WsDrag: @unchecked Sendable {
    private let ffi: WsDragFfi

    public init(minPane: Double? = nil) {
        ffi = WsDragFfi(minPane: minPane)
    }

    public func setGeom(canvas: CGSize, panes: [(key: String, rect: CGRect)]) {
        ffi.setGeom(
            canvas: WsRectDto(left: 0, top: 0, width: canvas.width, height: canvas.height),
            panes: panes.map { WsKeyRectDto(key: $0.key, rect: WsRectDto(left: $0.rect.minX, top: $0.rect.minY, width: $0.rect.width, height: $0.rect.height)) }
        )
    }

    @discardableResult
    public func down(_ p: CGPoint, kind: WsDragKind, key: String, pointer: UInt32 = 1) -> Bool {
        ffi.down(x: p.x, y: p.y, pointer: pointer, kind: kind.rawValue, key: key)
    }

    public func moved(_ p: CGPoint, swap: Bool, pointer: UInt32 = 1) -> WsDragState {
        ffi.moved(x: p.x, y: p.y, pointer: pointer, swapKey: swap)
    }

    public func swapChanged(_ swap: Bool) -> WsDragState { ffi.swapChanged(swapKey: swap) }
    public func up(pointer: UInt32 = 1) -> WsDrop? { ffi.up(pointer: pointer) }
    @discardableResult public func escape() -> Bool { ffi.escape() }
    public func cancel() { ffi.cancel() }
    public var tracking: Bool { ffi.tracking() }
}

public enum WsCompass {
    public static func tiles(_ rect: CGRect) -> [WsTile] {
        OrreryFFI.wsCompassTiles(left: rect.minX, top: rect.minY, width: rect.width, height: rect.height)
    }

    public static func fit(width: Double, height: Double, zone: String, min: Double) -> WsFit {
        OrreryFFI.wsDropFit(width: width, height: height, zone: zone, min: min)
    }
}
public typealias WsRect = OrreryFFI.WsRectDto
