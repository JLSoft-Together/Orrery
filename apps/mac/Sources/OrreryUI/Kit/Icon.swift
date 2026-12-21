import SwiftUI
import OrreryBridge

public enum Icon: String, Sendable, CaseIterable {
    case search = "magnifyingglass"
    case inbox = "tray"
    case tasks = "checklist"
    case settings = "gearshape"
    case help = "questionmark.circle"
    case folder = "folder"
    case branch = "arrow.triangle.branch"
    case chevronDown = "chevron.down"
    case close = "xmark"
    case plus = "plus"
    case more = "ellipsis"
    case terminal = "terminal"
    case chat = "text.bubble"
    case person = "person"
    case tool = "wrench.and.screwdriver"
    case toolFailed = "xmark.octagon"
    case split = "rectangle.split.2x1"
    case theme = "paintpalette"
    case jump = "arrow.right.circle"
    case ram = "memorychip"
    case sessions = "rectangle.stack"
    case hosts = "desktopcomputer"
    case live = "dot.radiowaves.left.and.right"
    case offline = "wifi.slash"
    case fixture = "shippingbox"
    case connecting = "arrow.circlepath"
    case claude = "asterisk"
    case codex = "hexagon"
    case deepseek = "water.waves"
    case at = "at"
    case slash = "slash.circle"
    case send = "paperplane"
    case working = "arrow.trianglehead.2.clockwise"
    case waiting = "clock"
    case questionBubble = "questionmark.bubble"
    case idle = "moon"
    case done = "checkmark.circle"
    case error = "xmark.circle"
    case unknown = "questionmark.circle.dashed"
    case file = "doc.text"
    case diff = "plus.forwardslash.minus"
    case refresh = "arrow.clockwise"
    case chevronUp = "chevron.up"
    case next = "chevron.down.circle"
    case bell = "bell"
    case textSize = "textformat.size"
    case globe = "globe"
    case model = "cpu"
    case review = "text.magnifyingglass"
    case minus = "minus"
    case binary = "doc.zipper"
    case info = "info.circle"
    case stage = "plus.circle"
    case unstage = "minus.circle"
    case discard = "arrow.uturn.backward"
    case commit = "checkmark.seal"
    case comment = "bubble.left"
    case wrap = "text.alignleft"
    case keyboard = "keyboard"
    case account = "person.crop.circle"
    case shield = "exclamationmark.shield"
    case worktree = "square.stack.3d.up"
    case sidebarHide = "sidebar.left"
    case sidebarShow = "sidebar.squares.left"
    case sidebarRight = "sidebar.right"
    case orbit = "circle.circle"
    case usage = "chart.bar"
    case pin = "pin"
    case star = "star"
    case rename = "pencil"
    case stop = "stop.circle"
    case copy = "doc.on.doc"
    case read = "eye"
    case edit = "square.and.pencil"
    case grid = "square.grid.2x2"
    case list = "list.bullet"
    case timeline = "chart.bar.xaxis"
    case openPane = "macwindow"
    case snooze = "bell.slash"
    case alarm = "alarm"
    case board = "rectangle.split.3x1"
    case compact = "rectangle.compress.vertical"
    case expand = "arrow.up.left.and.arrow.down.right"
    case command = "apple.terminal"
    case away = "figure.walk.arrival"
    case port = "network"
    case layouts = "square.grid.3x1.below.line.grid.1x2"
    case reopen = "arrow.uturn.left.circle"
    case overview = "square.grid.3x3"
    case focus = "scope"
    case project = "folder.badge.gearshape"
    case drag = "line.3.horizontal"
    case select = "checkmark.square"
    case run = "play.fill"
    case hotReload = "bolt"
    case device = "iphone"
    case emulator = "ipad.landscape"
    case wifi = "wifi"
    case disk = "internaldrive"
    case trash = "trash"
    case history = "clock.arrow.circlepath"
    case heat = "square.grid.3x3.fill"
    case plan = "list.bullet.rectangle"
    case prompt = "text.quote"
    case queue = "text.line.first.and.arrowtriangle.forward"
    case secret = "key"
    case clash = "exclamationmark.2"
    case mcpMissing = "exclamationmark.triangle"
    case quota = "gauge.with.dots.needle.50percent"
    case notifications = "bell.badge"
    case phone = "iphone.radiowaves.left.and.right"
    case shareOn = "eye.slash"
    case integrations = "puzzlepiece.extension"
    case data = "externaldrive"
    case workspace = "rectangle.3.group"
    case undo = "arrow.uturn.backward.circle"
    case log = "doc.plaintext"
    case crash = "ant"
    case map = "square.grid.3x2"
    case checkOn = "checkmark.square.fill"
    case checkOff = "square"
    case up = "arrow.up"
    case down = "arrow.down"
    case pause = "pause.fill"
    case importFile = "square.and.arrow.down"
    case exportFile = "square.and.arrow.up"
    case devtools = "hammer"
    case resources = "cpu.fill"
    case menuBar = "menubar.rectangle"
    case bookmark = "bookmark"
    case bookmarkOn = "bookmark.fill"
    case chevronRight = "chevron.right"
    case chevronLeft = "chevron.left"
    case check = "checkmark"
    case zoom = "magnifyingglass.circle"
    case camera = "camera"
    case sliders = "slider.horizontal.3"
    case qrcode = "qrcode"
    case laptop = "laptopcomputer"
    case rotate = "rotate.right"
    case tablet = "ipad"
    case stepDone = "checkmark.circle.fill"
    case stepActive = "record.circle"
    case stepPending = "circle.dashed"

    public static func status(_ s: SessionStatus) -> Icon {
        switch s {
        case .working: .working
        case .waiting: .questionBubble
        case .idle: .idle
        case .done: .check
        case .error: .error
        case .stale: .offline
        case .unknown: .unknown
        }
    }

    public static func provider(_ p: Provider) -> Icon {
        switch p {
        case .claude: .claude
        case .codex: .codex
        case .deepseek: .deepseek
        case .shell: .terminal
        }
    }
}

extension Provider {
    public var tone: Tone {
        switch self {
        case .codex: .agentCodex
        case .claude, .deepseek: .agentClaude
        case .shell: .tertiary
        }
    }
}

public struct KitIcon: View {
    @Environment(ThemeStore.self) private var theme
    let icon: Icon
    let size: IconSize
    let tone: Tone
    let weight: Font.Weight
    let decorative: Bool

    public init(_ icon: Icon, size: IconSize = .md, tone: Tone = .secondary, weight: Font.Weight = .regular, decorative: Bool = true) {
        self.decorative = decorative
        self.icon = icon
        self.size = size
        self.tone = tone
        self.weight = weight
    }

    public var body: some View {
        Image(systemName: icon.rawValue)
            .font(.system(size: size.rawValue, weight: weight))
            .foregroundStyle(tone.rgba(theme.palette).color)
            .frame(width: size.rawValue + 4, height: size.rawValue + 4)
            .accessibilityHidden(decorative)
    }
}

public struct KitText: View {
    @Environment(ThemeStore.self) private var theme
    let text: String
    let style: TypeStyle
    let tone: Tone
    let lines: Int?
    let truncation: Text.TruncationMode

    public init(_ text: String, _ style: TypeStyle = .body, tone: Tone = .primary, lines: Int? = 1, truncation: Text.TruncationMode = .tail) {
        self.text = text
        self.style = style
        self.tone = tone
        self.lines = lines
        self.truncation = truncation
    }

    public var body: some View {
        Text(text)
            .font(style.font)
            .foregroundStyle(tone.rgba(theme.palette).color)
            .lineLimit(lines)
            .truncationMode(truncation)
            .typeTracked()
    }
}
