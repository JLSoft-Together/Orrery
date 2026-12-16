import Foundation
@preconcurrency import OrreryFFI

public struct BrowserDevice: Sendable, Equatable, Identifiable {
    public var id: String
    public var width: Int
    public var height: Int

    public init(id: String, width: Int, height: Int) {
        self.id = id
        self.width = width
        self.height = height
    }

    public var isResponsive: Bool { width == 0 }
}

public struct BrowserFrameFit: Sendable, Equatable {
    public var width: Int
    public var height: Int
    public var scale: Double
}

public enum DevicesBridge {
    public static func browserDevices() -> [BrowserDevice] {
        OrreryFFI.devicesBrowserList().map { BrowserDevice(id: $0.id, width: Int($0.width), height: Int($0.height)) }
    }

    public static var zoomMin: Int { Int(OrreryFFI.devicesZoomMin()) }
    public static var zoomMax: Int { Int(OrreryFFI.devicesZoomMax()) }

    public static func stepZoom(_ zoom: Int, _ dir: Int) -> Int {
        Int(OrreryFFI.devicesStepZoom(zoom: Double(zoom), dir: Int32(clamping: dir)))
    }

    public static func frameFit(id: String, rotated: Bool, stageW: Double, stageH: Double, gutter: Double) -> BrowserFrameFit? {
        OrreryFFI.devicesFrameFit(id: id, rotated: rotated, stageW: stageW, stageH: stageH, gutter: gutter)
            .map { BrowserFrameFit(width: Int($0.width), height: Int($0.height), scale: $0.scale) }
    }
}
