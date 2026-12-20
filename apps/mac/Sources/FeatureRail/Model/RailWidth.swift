import Foundation
import OrreryUI

public enum RailWidthMode: Sendable, Equatable {
    case full, compact, icons
}

public enum RailWidth {
    public static let key = "ccm.mac.rail.width.v1"
    public static let minimum: CGFloat = 56
    public static let maximum: CGFloat = 360
    public static let snapBelow: CGFloat = 88
    public static let fullFrom: CGFloat = 200
    public static let compactFrom: CGFloat = 120
    public static var standard: CGFloat { Dim.Rail.width }

    public static func mode(for width: CGFloat) -> RailWidthMode {
        if width >= fullFrom { return .full }
        if width >= compactFrom { return .compact }
        return .icons
    }

    public static func clamp(_ width: CGFloat) -> CGFloat {
        min(max(width, minimum), maximum)
    }

    public static func settle(_ width: CGFloat) -> CGFloat {
        let w = clamp(width)
        return w < snapBelow ? minimum : w
    }
}
