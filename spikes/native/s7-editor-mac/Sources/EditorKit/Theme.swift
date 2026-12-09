import AppKit

struct EditorTheme {
    var font: NSFont
    var background: NSColor
    var foreground: NSColor
    var gutterBackground: NSColor
    var gutterText: NSColor
    var palette: [TokenKind: NSColor]

    static var dark: EditorTheme { EditorTheme(
        font: NSFont.monospacedSystemFont(ofSize: 12, weight: .regular),
        background: NSColor(srgbRed: 0.11, green: 0.12, blue: 0.14, alpha: 1),
        foreground: NSColor(srgbRed: 0.83, green: 0.85, blue: 0.88, alpha: 1),
        gutterBackground: NSColor(srgbRed: 0.09, green: 0.10, blue: 0.12, alpha: 1),
        gutterText: NSColor(srgbRed: 0.45, green: 0.48, blue: 0.53, alpha: 1),
        palette: [
            .keyword: NSColor(srgbRed: 0.78, green: 0.47, blue: 0.87, alpha: 1),
            .string: NSColor(srgbRed: 0.60, green: 0.80, blue: 0.45, alpha: 1),
            .comment: NSColor(srgbRed: 0.42, green: 0.48, blue: 0.53, alpha: 1),
            .number: NSColor(srgbRed: 0.85, green: 0.62, blue: 0.40, alpha: 1),
            .type: NSColor(srgbRed: 0.90, green: 0.78, blue: 0.45, alpha: 1),
            .function: NSColor(srgbRed: 0.38, green: 0.68, blue: 0.93, alpha: 1),
        ]
    ) }
}
