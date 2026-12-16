import Foundation
import OrreryBridge

extension RGBA {
    fileprivate func mixed(toward other: RGBA, _ amount: Double) -> RGBA {
        var c = self
        c.r += (other.r - r) * amount
        c.g += (other.g - g) * amount
        c.b += (other.b - b) * amount
        return c
    }

    fileprivate func readable(on backgrounds: [RGBA], min: Double, dark: Bool) -> RGBA {
        let target = RGBA(dark ? 0xffffff : 0x000000)
        for step in 0...20 {
            let c = mixed(toward: target, Double(step) * 0.05)
            if backgrounds.allSatisfy({ RGBA.contrast(c, $0) >= min }) { return c }
        }
        return target
    }
}

enum LightTerminal {
    static let ansi: [RGBA] = [
        0x1c1e22, 0xc4001a, 0x1b6f30, 0x7f5500, 0x1f5fc8, 0x8a2ca8, 0x0b6578, 0x6b6f78,
        0x55595f, 0xb3261e, 0x17804f, 0x855500, 0x1f6fe0, 0x7b3fc4, 0x0d7186, 0x3a3d44,
    ].map { RGBA($0) }

    static let palette = TerminalPalette(
        background: RGBA(0xfbfbfc), foreground: RGBA(0x1c1e22), cursor: RGBA(0x55555f),
        selection: RGBA(0xcdd9f0), ansi: ansi
    )
}

extension Palette {
    init(id: ThemeId, tokens t: TokensDto) {
        let dark = id.variant.isDark
        let black = RGBA(0x000000)
        let pure = id == .galaxy
        var terminal = TerminalPalette(
            background: RGBA(rgba8: t.well), foreground: RGBA(rgba8: t.wellInk),
            cursor: RGBA(rgba8: t.wellInk).with(alpha: 0.8), selection: RGBA(rgba8: t.wellSelection),
            ansi: [
                t.ansi0, t.ansi1, t.ansi2, t.ansi3, t.ansi4, t.ansi5, t.ansi6, t.ansi7,
                t.ansi8, t.ansi9, t.ansi10, t.ansi11, t.ansi12, t.ansi13, t.ansi14, t.ansi15,
            ].map { RGBA(rgba8: $0) }
        )
        if !dark && terminal.background.luminance < 0.5 { terminal = LightTerminal.palette }
        if pure { terminal.background = black }
        let surface = pure ? black : RGBA(rgba8: t.surface)
        let well = terminal.background
        let readable = { (c: UInt32) in RGBA(rgba8: c).readable(on: [surface, well], min: 4.5, dark: dark).with(alpha: 1) }
        self.init(
            isDark: dark,
            canvas: pure ? black : RGBA(rgba8: t.canvas),
            chrome: pure ? black : RGBA(rgba8: t.side),
            surface: surface,
            raised: RGBA(rgba8: t.raised),
            sunken: well,
            ink: RGBA(rgba8: t.ink), ink2: RGBA(rgba8: t.inkMuted), ink3: RGBA(rgba8: t.inkFaint),
            line: RGBA(rgba8: t.line), line2: RGBA(rgba8: t.lineStrong),
            accent: RGBA(rgba8: t.accent), onAccent: RGBA(rgba8: t.onAccent),
            working: RGBA(rgba8: t.working), waiting: RGBA(rgba8: t.waiting), idle: RGBA(rgba8: t.idle),
            done: RGBA(rgba8: t.done), error: RGBA(rgba8: t.error), stale: RGBA(rgba8: t.stale),
            agentClaude: RGBA(rgba8: t.agentClaude), agentCodex: RGBA(rgba8: t.agentCodex),
            terminal: terminal,
            syntax: SyntaxPalette(
                keyword: readable(t.synKeyword), string: readable(t.synString), comment: readable(t.synComment),
                number: readable(t.synNumber), type: readable(t.synType), function: readable(t.synFunc),
                variable: readable(t.synVar), punct: readable(t.wellInk)
            )
        )
    }
}
