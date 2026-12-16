import SwiftUI
import AppKit

public struct RGBA: Sendable, Equatable {
    public var r: Double, g: Double, b: Double, a: Double

    public init(_ hex: UInt32, alpha: Double = 1) {
        r = Double((hex >> 16) & 0xff) / 255
        g = Double((hex >> 8) & 0xff) / 255
        b = Double(hex & 0xff) / 255
        a = alpha
    }

    public init(rgba8 value: UInt32) {
        r = Double((value >> 24) & 0xff) / 255
        g = Double((value >> 16) & 0xff) / 255
        b = Double((value >> 8) & 0xff) / 255
        a = Double(value & 0xff) / 255
    }

    public func with(alpha: Double) -> RGBA {
        var c = self
        c.a = alpha
        return c
    }

    public var color: Color { Color(.sRGB, red: r, green: g, blue: b, opacity: a) }
    public var red16: UInt16 { UInt16((r * 65535).rounded()) }
    public var green16: UInt16 { UInt16((g * 65535).rounded()) }
    public var blue16: UInt16 { UInt16((b * 65535).rounded()) }
    public var nsColor: NSColor { NSColor(srgbRed: r, green: g, blue: b, alpha: a) }

    public func over(_ base: RGBA) -> RGBA {
        let out = a + base.a * (1 - a)
        guard out > 0 else { return RGBA(0, alpha: 0) }
        func mix(_ x: Double, _ y: Double) -> Double { (x * a + y * base.a * (1 - a)) / out }
        var c = RGBA(0)
        c.r = mix(r, base.r)
        c.g = mix(g, base.g)
        c.b = mix(b, base.b)
        c.a = out
        return c
    }

    public var luminance: Double {
        func lin(_ v: Double) -> Double { v <= 0.03928 ? v / 12.92 : pow((v + 0.055) / 1.055, 2.4) }
        return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
    }

    public static func contrast(_ x: RGBA, _ y: RGBA) -> Double {
        let (l1, l2) = (max(x.luminance, y.luminance), min(x.luminance, y.luminance))
        return (l1 + 0.05) / (l2 + 0.05)
    }
}

public struct TerminalPalette: Sendable, Equatable {
    public var background: RGBA
    public var foreground: RGBA
    public var cursor: RGBA
    public var selection: RGBA
    public var ansi: [RGBA]

    public init(background: RGBA, foreground: RGBA, cursor: RGBA, selection: RGBA, ansi: [RGBA]) {
        self.background = background
        self.foreground = foreground
        self.cursor = cursor
        self.selection = selection
        self.ansi = ansi
    }
}

public struct SyntaxPalette: Sendable, Equatable {
    public var keyword: RGBA
    public var string: RGBA
    public var comment: RGBA
    public var number: RGBA
    public var type: RGBA
    public var function: RGBA
    public var variable: RGBA
    public var punct: RGBA

    public static let light = SyntaxPalette(
        keyword: RGBA(0x9b2393), string: RGBA(0xc41a16), comment: RGBA(0x55606b),
        number: RGBA(0x1c00cf), type: RGBA(0x0b4f79), function: RGBA(0x2d6168),
        variable: RGBA(0x3a3d44), punct: RGBA(0x1c1e22)
    )

    public static let dark = SyntaxPalette(
        keyword: RGBA(0xff7ab2), string: RGBA(0xff8170), comment: RGBA(0x7f8c98),
        number: RGBA(0xd9c97c), type: RGBA(0x6bdfff), function: RGBA(0x67b7a4),
        variable: RGBA(0xb9c2cc), punct: RGBA(0xe6e8eb)
    )

    public var all: [RGBA] { [keyword, string, comment, number, type, function, variable, punct] }
}

public struct Palette: Sendable, Equatable {
    public var isDark: Bool
    public var canvas: RGBA
    public var chrome: RGBA
    public var surface: RGBA
    public var raised: RGBA
    public var sunken: RGBA
    public var ink: RGBA
    public var ink2: RGBA
    public var ink3: RGBA
    public var line: RGBA
    public var line2: RGBA
    public var accent: RGBA
    public var onAccent: RGBA
    public var working: RGBA
    public var waiting: RGBA
    public var idle: RGBA
    public var done: RGBA
    public var error: RGBA
    public var stale: RGBA
    public var agentClaude: RGBA
    public var agentCodex: RGBA
    public var terminal: TerminalPalette
    public var syntax: SyntaxPalette = .dark

    public var well: RGBA { terminal.background }

    public var hover: RGBA { ink.with(alpha: 0.06) }
    public var selected: RGBA { ink.with(alpha: 0.11) }
    public var shadowSmall: Color { Color.black.opacity(isDark ? 0.35 : 0.12) }
    public var shadowFloating: Color { Color.black.opacity(isDark ? 0.55 : 0.22) }
    public var scrim: Color { Color.black.opacity(isDark ? 0.6 : 0.35) }
}
