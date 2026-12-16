import AppKit
import SwiftTerm
import OrreryUI

enum TermTheme {
    static func apply(_ p: Palette, to v: TerminalView) {
        let t = p.terminal
        v.nativeBackgroundColor = t.background.nsColor
        v.nativeForegroundColor = t.foreground.nsColor
        v.caretColor = t.cursor.nsColor
        v.selectedTextBackgroundColor = t.selection.nsColor
        v.installColors(t.ansi.map { c in
            TermColor(red: c.red16, green: c.green16, blue: c.blue16)
        })
    }

    static func applyFont(size: CGFloat, to v: TerminalView) {
        v.font = Fonts.code(size: size, scaled: false)
    }
}
