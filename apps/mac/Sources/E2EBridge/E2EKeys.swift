import AppKit
import Foundation

public struct E2EKeyCombo: Sendable, Equatable {
    public var mods: NSEvent.ModifierFlags
    public var keyCode: UInt16
    public var chars: String
    public var charsPlain: String

    public static let codes: [String: UInt16] = [
        "a": 0, "s": 1, "d": 2, "f": 3, "h": 4, "g": 5, "z": 6, "x": 7, "c": 8, "v": 9, "b": 11, "q": 12, "w": 13, "e": 14, "r": 15,
        "y": 16, "t": 17, "1": 18, "2": 19, "3": 20, "4": 21, "6": 22, "5": 23, "=": 24, "9": 25, "7": 26, "-": 27, "8": 28, "0": 29,
        "]": 30, "o": 31, "u": 32, "[": 33, "i": 34, "p": 35, "l": 37, "j": 38, "'": 39, "k": 40, ";": 41, "\\": 42, ",": 43, "/": 44,
        "n": 45, "m": 46, ".": 47, "`": 50,
    ]

    static let named: [String: (UInt16, String)] = [
        "enter": (36, "\r"), "return": (36, "\r"), "tab": (48, "\t"), "space": (49, " "), "backspace": (51, "\u{7f}"),
        "delete": (117, String(UnicodeScalar(NSDeleteFunctionKey)!)), "escape": (53, "\u{1b}"), "esc": (53, "\u{1b}"),
        "arrowleft": (123, String(UnicodeScalar(NSLeftArrowFunctionKey)!)), "arrowright": (124, String(UnicodeScalar(NSRightArrowFunctionKey)!)),
        "arrowdown": (125, String(UnicodeScalar(NSDownArrowFunctionKey)!)), "arrowup": (126, String(UnicodeScalar(NSUpArrowFunctionKey)!)),
        "home": (115, String(UnicodeScalar(NSHomeFunctionKey)!)), "end": (119, String(UnicodeScalar(NSEndFunctionKey)!)),
        "pageup": (116, String(UnicodeScalar(NSPageUpFunctionKey)!)), "pagedown": (121, String(UnicodeScalar(NSPageDownFunctionKey)!)),
    ]

    static let fkeys: [UInt16] = [122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111]

    public static func parse(_ combo: String) throws(E2EFailure) -> E2EKeyCombo {
        let parts = combo.split(separator: "+", omittingEmptySubsequences: false).map { $0.trimmingCharacters(in: .whitespaces) }
        guard let keyRaw = parts.last, !keyRaw.isEmpty else {
            if combo.hasSuffix("++"), parts.count >= 2 { return try parse(String(combo.dropLast(2)) + "+Plus") }
            throw .badArgs("bad combo \(combo)")
        }
        var mods: NSEvent.ModifierFlags = []
        for m in parts.dropLast() {
            switch m.lowercased() {
            case "ctrl", "control": mods.insert(.control)
            case "cmd", "command", "meta", "super": mods.insert(.command)
            case "alt", "option", "opt": mods.insert(.option)
            case "shift": mods.insert(.shift)
            case "mod": mods.insert(.command)
            default: throw .badArgs("bad modifier \(m) in \(combo)")
            }
        }
        let key = keyRaw.lowercased()
        if key == "plus" { return E2EKeyCombo(mods: mods.union(.shift), keyCode: 24, chars: "+", charsPlain: "=") }
        if let (code, ch) = named[key] { return E2EKeyCombo(mods: mods, keyCode: code, chars: ch, charsPlain: ch) }
        if key.count >= 2, key.hasPrefix("f"), let n = Int(key.dropFirst()), (1...12).contains(n) {
            return E2EKeyCombo(mods: mods, keyCode: fkeys[n - 1], chars: "", charsPlain: "")
        }
        guard key.count == 1, let code = codes[key] else { throw .badArgs("unknown key \(keyRaw) in \(combo)") }
        let shifted = mods.contains(.shift) ? key.uppercased() : key
        let typed = mods.contains(.control) || mods.contains(.command) ? key : shifted
        return E2EKeyCombo(mods: mods, keyCode: code, chars: typed, charsPlain: key)
    }

    @MainActor
    public func events(windowNumber: Int) -> [NSEvent] {
        let down = NSEvent.keyEvent(with: .keyDown, location: .zero, modifierFlags: mods, timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: windowNumber, context: nil, characters: chars, charactersIgnoringModifiers: charsPlain, isARepeat: false, keyCode: keyCode)
        let up = NSEvent.keyEvent(with: .keyUp, location: .zero, modifierFlags: mods, timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: windowNumber, context: nil, characters: chars, charactersIgnoringModifiers: charsPlain, isARepeat: false, keyCode: keyCode)
        return [down, up].compactMap { $0 }
    }

    public static func modifiers(_ names: [String]) throws(E2EFailure) -> NSEvent.ModifierFlags {
        var m: NSEvent.ModifierFlags = []
        for n in names {
            switch n.lowercased() {
            case "ctrl", "control": m.insert(.control)
            case "cmd", "command", "meta", "mod": m.insert(.command)
            case "alt", "option": m.insert(.option)
            case "shift": m.insert(.shift)
            default: throw .badArgs("bad modifier \(n)")
            }
        }
        return m
    }
}
