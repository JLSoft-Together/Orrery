import Foundation
@preconcurrency import OrreryFFI

public enum MotionMode: String, Sendable, CaseIterable, Equatable {
    case full, reduced, off

    init(_ dto: MotionModeDto) {
        switch dto {
        case .full: self = .full
        case .reduced: self = .reduced
        case .off: self = .off
        }
    }

    var dto: MotionModeDto {
        switch self {
        case .full: .full
        case .reduced: .reduced
        case .off: .off
        }
    }
}

public enum MotionToken: Sendable, CaseIterable, Equatable {
    case instant, press, fast, base, slow, signal

    var dto: MotionTokenDto {
        switch self {
        case .instant: .instant
        case .press: .press
        case .fast: .fast
        case .base: .base
        case .slow: .slow
        case .signal: .signal
        }
    }
}

public enum MotionEase: Sendable, CaseIterable, Equatable {
    case standard, enter, exit

    var dto: MotionEaseDto {
        switch self {
        case .standard: .standard
        case .enter: .enter
        case .exit: .exit
        }
    }
}

public struct SpinnerFrame: Sendable, Equatable {
    public let rotating: Bool
    public let angleDeg: Double
    public let sweepDeg: Double
}

public struct CheckPop: Sendable, Equatable {
    public let scale: Double
    public let eased: Double
}

public struct SkyLayerInfo: Sendable, Equatable {
    public let name: String
    public let tileW: Int
    public let tileH: Int
    public let opacity: Double
}

public struct SkyTile: Sendable, Equatable {
    public let width: Int
    public let height: Int
    public let rgba: Data
}

public struct SkyGrid: Sendable, Equatable {
    public let cols: Int
    public let rows: Int
}

public enum MotionBridge {
    public static func effective(stored: String?, osReduced: Bool) -> MotionMode {
        MotionMode(OrreryFFI.motionEffective(stored: stored, osReduced: osReduced))
    }

    public static func tokenMs(_ mode: MotionMode, _ token: MotionToken) -> Int {
        Int(OrreryFFI.motionTokenMs(mode: mode.dto, token: token.dto))
    }

    public static func animates(_ mode: MotionMode) -> Bool {
        OrreryFFI.motionParams(mode: mode.dto).animates
    }

    public static func moves(_ mode: MotionMode) -> Bool {
        OrreryFFI.motionParams(mode: mode.dto).moves
    }

    public static func easePoints(_ ease: MotionEase) -> [Double] {
        OrreryFFI.motionEasePoints(ease: ease.dto).map(Double.init)
    }

    public static func easeValue(_ ease: MotionEase, _ t: Double) -> Double {
        Double(OrreryFFI.motionEaseValue(ease: ease.dto, t: Float(t)))
    }

    public static func spinnerFrame(_ mode: MotionMode, elapsedMs: UInt64) -> SpinnerFrame {
        let f = OrreryFFI.motionSpinnerFrame(mode: mode.dto, elapsedMs: elapsedMs)
        return SpinnerFrame(rotating: f.rotating, angleDeg: Double(f.angleDeg), sweepDeg: Double(f.sweepDeg))
    }

    public static func bellAngleDeg(_ mode: MotionMode, elapsedMs: UInt32) -> Double {
        Double(OrreryFFI.motionBellAngleDeg(mode: mode.dto, elapsedMs: elapsedMs))
    }

    public static func checkPop(_ mode: MotionMode, elapsedMs: UInt32) -> CheckPop {
        let c = OrreryFFI.motionCheckPop(mode: mode.dto, elapsedMs: elapsedMs)
        return CheckPop(scale: Double(c.scale), eased: Double(c.eased))
    }

    public static func skyLayers(starsOn: Bool, dark: Bool) -> [SkyLayerInfo] {
        OrreryFFI.skyLayers(starsOn: starsOn, dark: dark).map {
            SkyLayerInfo(name: $0.name, tileW: Int($0.tileW), tileH: Int($0.tileH), opacity: Double($0.opacity))
        }
    }

    public static func skyRasterize(layer: String, scale: Int) -> SkyTile? {
        OrreryFFI.skyRasterize(layer: layer, scale: UInt32(clamping: scale)).map {
            SkyTile(width: Int($0.width), height: Int($0.height), rgba: $0.rgba)
        }
    }

    public static func skyTileGrid(widthPx: Int, heightPx: Int, layer: String, scale: Int) -> SkyGrid? {
        OrreryFFI.skyTileGrid(widthPx: UInt32(clamping: widthPx), heightPx: UInt32(clamping: heightPx), layer: layer, scale: UInt32(clamping: scale))
            .map { SkyGrid(cols: Int($0.cols), rows: Int($0.rows)) }
    }
}
