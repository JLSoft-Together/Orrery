import Foundation

public enum ThemeId: String, Sendable, CaseIterable, Identifiable {
    case orreryLight = "orrery-light"
    case orreryDark = "orrery-dark"
    case galaxy

    public var id: String { rawValue }

    public var labelKey: String {
        switch self {
        case .orreryLight: "theme.orreryLight"
        case .orreryDark: "theme.orreryDark"
        case .galaxy: "theme.galaxy"
        }
    }

    public var palette: Palette {
        switch self {
        case .orreryLight: Themes.orreryLight
        case .orreryDark: Themes.orreryDark
        case .galaxy: Themes.galaxy
        }
    }
}

public enum Themes {
    static let ansiDark: [RGBA] = [
        0x1c1c1e, 0xff453a, 0x30d158, 0xffd60a, 0x0a84ff, 0xbf5af2, 0x64d2ff, 0xd1d1d6,
        0x8e8e93, 0xff6961, 0x4ae36d, 0xffe55c, 0x409cff, 0xda8fff, 0x8be3ff, 0xf5f5f7,
    ].map { RGBA($0) }

    static let ansiLight: [RGBA] = [
        0x1c1e22, 0xc4001a, 0x1b6f30, 0x7f5500, 0x1f5fc8, 0x8a2ca8, 0x0b6578, 0x6b6f78,
        0x55595f, 0xb3261e, 0x17804f, 0x855500, 0x1f6fe0, 0x7b3fc4, 0x0d7186, 0x3a3d44,
    ].map { RGBA($0) }

    static func darkTerminal(_ background: RGBA) -> TerminalPalette {
        TerminalPalette(
            background: background, foreground: RGBA(0xe5e5ea), cursor: RGBA(0xe5e5ea, alpha: 0.8),
            selection: RGBA(0x36325a), ansi: ansiDark
        )
    }

    public static let orreryDark = Palette(
        isDark: true,
        canvas: RGBA(0x131315), chrome: RGBA(0x161619), surface: RGBA(0x1b1b1f), raised: RGBA(0x232329),
        sunken: RGBA(0x111113),
        ink: RGBA(0xececf1), ink2: RGBA(0x9b9ba7), ink3: RGBA(0x8e8e9a),
        line: RGBA(0xececf1, alpha: 0.07), line2: RGBA(0xececf1, alpha: 0.14),
        accent: RGBA(0xe8835d), onAccent: RGBA(0x1a110d),
        working: RGBA(0xf5a524), waiting: RGBA(0xf7d046), idle: RGBA(0x8e8e9a), done: RGBA(0x4cc38a),
        error: RGBA(0xff6b6b), stale: RGBA(0x8e8e9a),
        agentClaude: RGBA(0xd97757), agentCodex: RGBA(0x9d8cf8),
        terminal: darkTerminal(RGBA(0x17171a))
    )

    public static let orreryLight = Palette(
        isDark: false,
        canvas: RGBA(0xe9e9ee), chrome: RGBA(0xf3f3f6), surface: RGBA(0xffffff), raised: RGBA(0xffffff),
        sunken: RGBA(0xececf1),
        ink: RGBA(0x17171c), ink2: RGBA(0x55555f), ink3: RGBA(0x61616c),
        line: RGBA(0x17171c, alpha: 0.09), line2: RGBA(0x17171c, alpha: 0.18),
        accent: RGBA(0xbd5128), onAccent: RGBA(0xffffff),
        working: RGBA(0xb02f00), waiting: RGBA(0x7f5500), idle: RGBA(0x61616c), done: RGBA(0x1b6f30),
        error: RGBA(0xc4001a), stale: RGBA(0x64646e),
        agentClaude: RGBA(0xc15f3c), agentCodex: RGBA(0x6a4fc9),
        terminal: TerminalPalette(
            background: RGBA(0xfbfbfc), foreground: RGBA(0x1c1e22), cursor: RGBA(0x55555f),
            selection: RGBA(0xcdd9f0), ansi: ansiLight
        ),
        syntax: .light
    )

    public static let galaxy = Palette(
        isDark: true,
        canvas: RGBA(0x000000), chrome: RGBA(0x000000), surface: RGBA(0x000000), raised: RGBA(0x0b0b0e),
        sunken: RGBA(0x000000),
        ink: RGBA(0xececf1), ink2: RGBA(0xa6a6b0), ink3: RGBA(0x85858f),
        line: RGBA(0xececf1, alpha: 0.11), line2: RGBA(0xececf1, alpha: 0.18),
        accent: RGBA(0xe8835d), onAccent: RGBA(0x1a110d),
        working: RGBA(0xf5a524), waiting: RGBA(0xf7d046), idle: RGBA(0x8e8e9a), done: RGBA(0x4cc38a),
        error: RGBA(0xff6b6b), stale: RGBA(0x8e8e9a),
        agentClaude: RGBA(0xd97757), agentCodex: RGBA(0x9d8cf8),
        terminal: darkTerminal(RGBA(0x000000))
    )
}
