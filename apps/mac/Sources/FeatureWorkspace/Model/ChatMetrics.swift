import CoreGraphics
import OrreryUI

public enum ChatMetrics {
    public static let naturalLine = 1.2

    public static func margin(width: CGFloat) -> CGFloat {
        width >= Dim.Chat.wideFrom ? Dim.Chat.marginWide : Dim.Chat.margin
    }

    public static func column(width: CGFloat) -> CGFloat {
        min(max(width - margin(width: width) * 2, 0), Dim.Chat.column)
    }

    public static func userMax(column: CGFloat) -> CGFloat {
        column * Dim.Chat.userMax
    }

    public static var lineSpacing: CGFloat {
        Dim.Chat.text * (Dim.Chat.line - naturalLine)
    }
}
