import AppKit

struct TermKeyInput: Equatable {
    let keyCode: UInt16
    let mods: NSEvent.ModifierFlags

    init(keyCode: UInt16, mods: NSEvent.ModifierFlags) {
        self.keyCode = keyCode
        self.mods = mods.intersection([.shift, .control, .option, .command])
    }

    init(_ event: NSEvent) {
        self.init(keyCode: event.keyCode, mods: event.modifierFlags)
    }
}

struct TermKeyContext: Equatable {
    var parked = false
    var isShell = true
    var agentInside = false
    var marksOn = true
    var canHistory = false
    var hasSelection = false
    var composing = false
    var clipboardImage = false

    var runsAgent: Bool { !isShell || agentInside }
}

enum TermKeyAction: Equatable {
    case pass
    case swallow
    case wake
    case send([UInt8])
    case bookmarkToggle
    case bookmarkJump(Int)
    case history
    case find
    case markJump(Int)
    case copy
}

enum TermKeys {
    static let returnKey: UInt16 = 36
    static let keypadEnter: UInt16 = 76
    static let keyM: UInt16 = 46
    static let keyH: UInt16 = 4
    static let keyF: UInt16 = 3
    static let keyC: UInt16 = 8
    static let upArrow: UInt16 = 126
    static let downArrow: UInt16 = 125
    static let newline: [UInt8] = [0x0a]
    static let newlineMods: [NSEvent.ModifierFlags] = [.shift, .control, .option]
    static let keyV: UInt16 = 9
    static let agentImagePaste: [UInt8] = [0x16]

    static func hasImage(_ types: [NSPasteboard.PasteboardType]) -> Bool {
        guard !types.contains(.fileURL), !types.contains(.string) else { return false }
        return types.contains(.png) || types.contains(.tiff)
    }

    static func decide(_ k: TermKeyInput, _ c: TermKeyContext) -> TermKeyAction {
        if c.composing { return .pass }
        let m = k.mods
        let enter = k.keyCode == returnKey || k.keyCode == keypadEnter
        if c.parked {
            if m.contains(.command) { return .pass }
            return enter && m.isEmpty ? .wake : .swallow
        }
        if c.isShell && c.marksOn {
            if m == [.control, .option] {
                switch k.keyCode {
                case keyM: return .bookmarkToggle
                case upArrow: return .bookmarkJump(-1)
                case downArrow: return .bookmarkJump(1)
                default: break
                }
            }
            if c.canHistory, k.keyCode == keyH, m == [.command, .shift] { return .history }
        }
        if enter, c.runsAgent, newlineMods.contains(m) { return .send(newline) }
        if m == .command {
            switch k.keyCode {
            case keyF: return .find
            case keyV where c.runsAgent && c.clipboardImage: return .send(agentImagePaste)
            case keyC where c.hasSelection: return .copy
            case upArrow where c.marksOn: return .markJump(-1)
            case downArrow where c.marksOn: return .markJump(1)
            default: break
            }
        }
        return .pass
    }
}

enum TermMarkNav {
    static func target(lines: [Int], top: Int, rows: Int, dir: Int) -> Int? {
        let sorted = Array(Set(lines)).sorted()
        if dir < 0 { return sorted.last { $0 < top } }
        return sorted.first { $0 >= top + rows }
    }
}
