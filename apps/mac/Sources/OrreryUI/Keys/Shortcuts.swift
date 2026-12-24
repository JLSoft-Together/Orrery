import AppKit

public struct Mods: OptionSet, Sendable, Hashable {
    public let rawValue: Int
    public init(rawValue: Int) { self.rawValue = rawValue }
    public static let command = Mods(rawValue: 1)
    public static let control = Mods(rawValue: 2)
    public static let option = Mods(rawValue: 4)
    public static let shift = Mods(rawValue: 8)

    public var appKit: NSEvent.ModifierFlags {
        var f: NSEvent.ModifierFlags = []
        if contains(.command) { f.insert(.command) }
        if contains(.control) { f.insert(.control) }
        if contains(.option) { f.insert(.option) }
        if contains(.shift) { f.insert(.shift) }
        return f
    }
}

public struct Shortcut: Sendable, Hashable {
    public var key: String
    public var mods: Mods

    public init(_ key: String, _ mods: Mods) {
        self.key = key
        self.mods = mods
    }

    public var display: String {
        var s = ""
        if mods.contains(.control) { s += "⌃" }
        if mods.contains(.option) { s += "⌥" }
        if mods.contains(.shift) { s += "⇧" }
        if mods.contains(.command) { s += "⌘" }
        return s + (key == "\t" ? "⇥" : key.uppercased())
    }
}

public extension CommandId {
    static let orbitEnabled = false

    var isOrbitEntry: Bool { self == .orbit || self == .commandPanel }
}

public enum CommandId: String, Sendable, CaseIterable {
    case palette, jump, newSession, newShell, splitRight, closeTab, toggleChat, needsYou, orbit, usage, files, changes, gitLog, settings, nextTheme
    case compact, commandPanel, reopenClosed, overview, focusMode, projects, layouts
    case run, devices, disk, history, planBoard, prompts, queue, agentTools, devTools
    case zoomIn, zoomOut, zoomReset
    case toggleRail, filterRail, shareMode, answerNext, sideRight
    case paneZoom, dimInactive
    case focusLeft, focusRight, focusUp, focusDown, swapLeft, swapRight, swapUp, swapDown

    public var titleKey: String { "cmd.\(rawValue)" }

    public var shortcut: Shortcut? {
        switch self {
        case .palette: Shortcut("k", .command)
        case .jump: Shortcut("j", .command)
        case .newSession: Shortcut("n", .command)
        case .newShell: Shortcut("t", .command)
        case .splitRight: Shortcut("d", .command)
        case .closeTab: Shortcut("w", .command)
        case .toggleChat: Shortcut(".", .control)
        case .needsYou: Shortcut("i", .command)
        case .orbit: Shortcut("o", [.command, .shift])
        case .usage: Shortcut("u", [.command, .shift])
        case .files: Shortcut("e", [.command, .shift])
        case .changes: Shortcut("g", [.command, .shift])
        case .gitLog: Shortcut("l", [.command, .shift])
        case .settings: Shortcut(",", .command)
        case .nextTheme: nil
        case .compact: Shortcut("m", [.command, .shift])
        case .commandPanel: Shortcut("`", .control)
        case .reopenClosed: Shortcut("t", [.command, .shift])
        case .overview: Shortcut("\t", .control)
        case .focusMode: Shortcut(".", .command)
        case .projects: Shortcut("p", [.control, .option])
        case .layouts: Shortcut("l", [.command, .option])
        case .run: Shortcut("r", [.command, .shift])
        case .devices: Shortcut("d", [.command, .shift])
        case .disk: nil
        case .history: Shortcut("y", [.command, .shift])
        case .planBoard: Shortcut("b", [.command, .shift])
        case .prompts: Shortcut(";", .command)
        case .queue: Shortcut("q", [.command, .shift])
        case .agentTools, .devTools: nil
        case .zoomIn: Shortcut("=", .command)
        case .zoomOut: Shortcut("-", .command)
        case .zoomReset: Shortcut("0", .command)
        case .toggleRail: Shortcut("b", [.command, .option])
        case .filterRail: Shortcut("f", [.command, .option])
        case .shareMode: Shortcut("h", [.control, .option])
        case .answerNext: Shortcut("q", [.control, .option])
        case .sideRight: Shortcut("l", .command)
        case .paneZoom: Shortcut("↩", [.command, .shift])
        case .dimInactive: nil
        case .focusLeft: Shortcut("←", [.command, .option])
        case .focusRight: Shortcut("→", [.command, .option])
        case .focusUp: Shortcut("↑", [.command, .option])
        case .focusDown: Shortcut("↓", [.command, .option])
        case .swapLeft: Shortcut("←", [.command, .option, .shift])
        case .swapRight: Shortcut("→", [.command, .option, .shift])
        case .swapUp: Shortcut("↑", [.command, .option, .shift])
        case .swapDown: Shortcut("↓", [.command, .option, .shift])
        }
    }

    public var icon: Icon {
        switch self {
        case .palette: .search
        case .jump: .jump
        case .newSession: .plus
        case .newShell: .terminal
        case .splitRight: .split
        case .closeTab: .close
        case .toggleChat: .chat
        case .needsYou: .inbox
        case .orbit: .orbit
        case .usage: .usage
        case .files: .folder
        case .changes: .diff
        case .gitLog: .branch
        case .settings: .settings
        case .nextTheme: .theme
        case .compact: .compact
        case .commandPanel: .command
        case .reopenClosed: .reopen
        case .overview: .overview
        case .focusMode: .focus
        case .projects: .project
        case .layouts: .layouts
        case .run: .run
        case .devices: .device
        case .disk: .disk
        case .history: .history
        case .planBoard: .plan
        case .prompts: .prompt
        case .queue: .queue
        case .agentTools: .settings
        case .devTools: .command
        case .zoomIn, .zoomOut, .zoomReset: .zoom
        case .toggleRail: .sidebarHide
        case .filterRail: .search
        case .shareMode: .shareOn
        case .answerNext: .inbox
        case .sideRight: .sidebarRight
        case .paneZoom: .zoom
        case .dimInactive: .read
        case .focusLeft, .focusRight, .focusUp, .focusDown: .focus
        case .swapLeft, .swapRight, .swapUp, .swapDown: .layouts
        }
    }
}
