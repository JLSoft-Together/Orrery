import CoreGraphics

public enum DiffLevel: Sendable { case background, gutter, word }

public enum DiffSide: Sendable { case added, removed }

extension Dim {
    public enum DiffAlpha {
        public static func value(_ side: DiffSide, _ level: DiffLevel, dark: Bool) -> Double {
            switch (side, level) {
            case (.added, .background): dark ? DiffTint.addedDark : DiffTint.addedLight
            case (.removed, .background): dark ? DiffTint.removedDark : DiffTint.removedLight
            case (.added, .gutter): dark ? DiffTint.addedGutterDark : DiffTint.addedGutterLight
            case (.removed, .gutter): dark ? DiffTint.removedGutterDark : DiffTint.removedGutterLight
            case (_, .word): dark ? DiffTint.wordDark : DiffTint.wordLight
            }
        }

        public static func gutterRatio(_ side: DiffSide, dark: Bool) -> Double {
            value(side, .gutter, dark: dark) / value(side, .background, dark: dark)
        }
    }

    public enum GitLane {
        public static let light: [UInt32] = [0xffb000, 0xdc267f, 0x994f00, 0x40b0a6, 0xb66dff]
        public static let dark: [UInt32] = [0xffb000, 0xdc267f, 0xce9178, 0x40b0a6, 0xb66dff]
        public static let pad: CGFloat = 11

        public static func slot(_ color: Int) -> Int { ((color % colors) + colors) % colors }

        public static func hex(_ color: Int, dark isDark: Bool) -> UInt32 {
            (isDark ? dark : light)[slot(color)]
        }

        private static var colors: Int { GitLog.colors }
    }

    public enum FileRow {
        public static let height: CGFloat = Files.row
        public static let icon: CGFloat = Files.rowIcon
        public static let indent: CGFloat = 10
    }

    public enum ScopeChip {
        public static let height: CGFloat = PaletteBox.chip
        public static let text: CGFloat = PaletteBox.chipText
        public static let radius: CGFloat = PaletteBox.chipRadius
        public static let padX: CGFloat = PaletteBox.chipPadX
        public static let gap: CGFloat = 4
        public static let barPadX: CGFloat = 12
        public static let barPadY: CGFloat = 6
    }
}
