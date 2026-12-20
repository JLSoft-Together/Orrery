import CoreGraphics

public enum KitButtonSize: CaseIterable, Sendable {
    case lg, md, sm, xs

    public var height: CGFloat {
        switch self {
        case .lg: Dim.Button.lg
        case .md: Dim.Button.md
        case .sm: Dim.Button.sm
        case .xs: Dim.Button.xs
        }
    }

    public func padX(glyphOnly: Bool = false) -> CGFloat {
        switch (self, glyphOnly) {
        case (.lg, false): Dim.Button.lgPadX
        case (.lg, true): Space.xl
        case (.md, false): Dim.Button.mdPadX
        case (.md, true): Space.lg
        case (.sm, false): Dim.Button.smPadX
        case (.sm, true): Space.md
        case (.xs, false): Dim.Button.xsPadX
        case (.xs, true): Space.sm
        }
    }

    public var gap: CGFloat {
        switch self {
        case .lg: Dim.Button.gap
        case .md, .sm: Space.sm
        case .xs: Space.xs
        }
    }

    public var text: CGFloat {
        switch self {
        case .lg, .md: Dim.Button.text
        case .sm, .xs: Dim.Button.textSmall
        }
    }

    public var icon: CGFloat { self == .xs ? Space.xl : Dim.Button.icon }

    public var style: TypeStyle {
        switch self {
        case .lg, .md: .bodyLargeStrong
        case .sm, .xs: .smallStrong
        }
    }
}

public enum KitDialogSize: CaseIterable, Sendable {
    case sm, md, lg, xl

    public var width: CGFloat {
        switch self {
        case .sm: Dim.Dialog.sm
        case .md: Dim.Dialog.md
        case .lg: Dim.Dialog.lg
        case .xl: Dim.Dialog.xl
        }
    }
}

public enum KitFieldSize: CaseIterable, Sendable {
    case regular, small

    public var height: CGFloat { self == .regular ? Dim.Field.height : Dim.Field.heightSmall }
    public var text: CGFloat { self == .regular ? Dim.Field.text : Dim.Field.textSmall }
    public var style: TypeStyle { self == .regular ? .bodyLarge : .small }
}

public struct KitSwitchMetrics: Equatable, Sendable {
    public var compact: Bool

    public init(compact: Bool = false) {
        self.compact = compact
    }

    public var width: CGFloat { compact ? Dim.Toggle.widthSmall : Dim.Toggle.width }
    public var height: CGFloat { compact ? Dim.Toggle.heightSmall : Dim.Toggle.height }
    public var knob: CGFloat { compact ? Dim.Toggle.knobSmall : Dim.Toggle.knob }
    public var inset: CGFloat { (height - knob) / 2 }
    public var travel: CGFloat { width - knob - inset * 2 }
}

public enum KitMenuMetrics {
    public static func width(content: CGFloat) -> CGFloat { max(content + Dim.Menu.pad * 2, Dim.Menu.minWidth) }
    public static func height(rows: Int, separators: Int) -> CGFloat {
        Dim.Menu.pad * 2 + CGFloat(rows) * Dim.Menu.row + CGFloat(separators) * (Dim.Menu.gap + 1)
    }
}

public enum KitToastMetrics {
    public static let closeIcon: CGFloat = 12
}
