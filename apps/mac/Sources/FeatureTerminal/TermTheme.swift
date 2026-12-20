import AppKit
import SwiftTerm
import OrreryUI

@MainActor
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
        if let hub = v as? HubTerminalView, t.ansi.count > 3 {
            hub.overlay.colors = TermOverlayView.Colors(ok: t.ansi[2].nsColor, failed: t.ansi[1].nsColor, bookmark: t.ansi[3].nsColor, link: t.foreground.nsColor)
            hub.overlay.needsDisplay = true
        }
    }

    static func applyFont(size: CGFloat, to v: TerminalView) {
        let font = Fonts.code(size: size, scaled: false)
        v.font = font
        let fit = TermFit.cachedSpacing(for: font)
        if v.lineSpacing != fit { v.lineSpacing = fit }
    }
}
