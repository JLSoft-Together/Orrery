import SwiftUI
import OrreryBridge

extension SessionStatus {
    public var symbol: String { Icon.status(self).rawValue }
    public var labelKey: String { "status.\(rawValue)" }

    public func tint(_ p: Palette) -> RGBA {
        switch self {
        case .working: p.working
        case .waiting: p.waiting
        case .idle: p.idle
        case .done: p.done
        case .error: p.error
        case .stale, .unknown: p.stale
        }
    }
}

public struct StatusIcon: View {
    @Environment(ThemeStore.self) private var theme
    let status: SessionStatus
    let size: IconSize

    public init(_ status: SessionStatus, size: IconSize = .md) {
        self.status = status
        self.size = size
    }

    public var body: some View {
        Group {
            switch StatusMarkPlan.shape(status) {
            case .spinner:
                SpinnerMark(side: size.rawValue, ink: status.tint(theme.palette))
                    .frame(width: size.rawValue + Dim.StatusMark.framePad, height: size.rawValue + Dim.StatusMark.framePad)
            case .glyph(let icon):
                KitIcon(icon, size: size, tone: .status(status), weight: .semibold, decorative: false)
            }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(L.s(status.labelKey))
    }
}

public struct StatusBadge: View {
    let status: SessionStatus
    let showsText: Bool

    public init(_ status: SessionStatus, showsText: Bool = true) {
        self.status = status
        self.showsText = showsText
    }

    public var body: some View {
        HStack(spacing: Space.xs) {
            StatusIcon(status)
            if showsText {
                KitText(L.s(status.labelKey), .small, tone: .status(status)).fixedSize()
            }
        }
        .accessibilityElement(children: .combine)
    }
}

public struct StatusDot: View {
    @Environment(ThemeStore.self) private var theme
    let on: Bool
    let label: String

    public init(on: Bool, label: String) {
        self.on = on
        self.label = label
    }

    public var body: some View {
        Circle()
            .fill((on ? theme.palette.done : theme.palette.ink3).color)
            .frame(width: Size.dot, height: Size.dot)
            .accessibilityLabel(label)
            .accessibilityValue(L.s(on ? "control.on" : "control.off"))
    }
}

extension MachineReach {
    public var labelKey: String { "machine.reach.\(rawValue)" }

    public func tint(_ p: Palette) -> RGBA {
        switch self {
        case .online: p.done
        case .stale: p.waiting
        case .offline: p.ink3
        }
    }
}

public struct MachineDot: View {
    @Environment(ThemeStore.self) private var theme
    let reach: MachineReach

    public init(_ reach: MachineReach) {
        self.reach = reach
    }

    public var body: some View {
        Circle()
            .fill(reach.tint(theme.palette).color)
            .frame(width: Size.dot, height: Size.dot)
            .accessibilityLabel(L.s(reach.labelKey))
    }
}

public struct RoleBadge: View {
    let role: PeerRole

    public init(_ role: PeerRole) {
        self.role = role
    }

    public var body: some View {
        Tag(L.s("role.\(role.rawValue)"))
            .help(L.s("role.help.\(role.rawValue)"))
            .accessibilityLabel(L.f("role.a11y", L.s("role.\(role.rawValue)")))
    }
}
