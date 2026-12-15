import AppKit
import Foundation
import OrreryUI

struct MenuChord: Decodable, Equatable, Sendable {
    let mods: [String]
    let code: String
}

struct MenuItemSpec: Decodable, Equatable, Sendable {
    let commandId: String
    let titleKey: String
    let shortcut: MenuChord
    let enabled: Bool
    let check: Bool?
}

enum MenuEntry: Decodable, Equatable, Sendable {
    case item(MenuItemSpec)
    case separator

    private enum Keys: String, CodingKey { case kind }

    init(from decoder: Decoder) throws {
        let kind = try decoder.container(keyedBy: Keys.self).decode(String.self, forKey: .kind)
        switch kind {
        case "item": self = .item(try MenuItemSpec(from: decoder))
        case "separator": self = .separator
        default: throw DecodingError.dataCorrupted(.init(codingPath: decoder.codingPath, debugDescription: "menu entry kind \(kind)"))
        }
    }
}

struct MenuSection: Decodable, Equatable, Sendable {
    let id: String
    let titleKey: String
    let entries: [MenuEntry]
}

struct MenuSpec: Decodable, Equatable, Sendable {
    let menus: [MenuSection]

    static func decode(_ json: String) -> MenuSpec? {
        try? JSONDecoder().decode(MenuSpec.self, from: Data(json.utf8))
    }

    var commandIds: [String] {
        menus.flatMap { $0.entries }.compactMap { if case .item(let i) = $0 { i.commandId } else { nil } }
    }
}

enum KeyEquivalents {
    static func mask(_ mods: [String]) -> NSEvent.ModifierFlags {
        var f: NSEvent.ModifierFlags = []
        for m in mods {
            switch m {
            case "Ctrl": f.insert(.control)
            case "Alt": f.insert(.option)
            case "Shift": f.insert(.shift)
            case "Mod": f.insert(.command)
            default: break
            }
        }
        return f
    }

    private static func function(_ base: Int, _ offset: Int = 0) -> String {
        String(UnicodeScalar(UInt32(base + offset)).map(Character.init) ?? " ")
    }

    static func key(_ code: String) -> String? {
        if code.hasPrefix("Key"), code.count == 4 { return code.dropFirst(3).lowercased() }
        if code.hasPrefix("Digit"), code.count == 6 { return String(code.dropFirst(5)) }
        if code.hasPrefix("F"), let n = Int(code.dropFirst()), (1...12).contains(n) { return function(NSF1FunctionKey, n - 1) }
        switch code {
        case "Tab": return "\t"
        case "Enter": return "\r"
        case "Escape": return "\u{1b}"
        case "Space": return " "
        case "Backspace": return "\u{8}"
        case "Delete": return function(NSDeleteFunctionKey)
        case "PageUp": return function(NSPageUpFunctionKey)
        case "PageDown": return function(NSPageDownFunctionKey)
        case "Home": return function(NSHomeFunctionKey)
        case "End": return function(NSEndFunctionKey)
        case "ArrowLeft": return function(NSLeftArrowFunctionKey)
        case "ArrowRight": return function(NSRightArrowFunctionKey)
        case "ArrowUp": return function(NSUpArrowFunctionKey)
        case "ArrowDown": return function(NSDownArrowFunctionKey)
        case "Backquote": return "`"
        case "Minus": return "-"
        case "Equal": return "="
        case "Period": return "."
        case "Comma": return ","
        case "Slash": return "/"
        case "Semicolon": return ";"
        case "Quote": return "'"
        case "BracketLeft": return "["
        case "BracketRight": return "]"
        case "Backslash": return "\\"
        default: return nil
        }
    }
}

@MainActor
enum MenuSpecBuilder {
    static func build(_ spec: MenuSpec, target: AnyObject?, action: Selector) -> [NSMenuItem] {
        spec.menus.map { section in
            let holder = NSMenuItem(title: L.s(section.titleKey), action: nil, keyEquivalent: "")
            let menu = NSMenu(title: L.s(section.titleKey))
            for entry in section.entries {
                switch entry {
                case .separator: menu.addItem(.separator())
                case .item(let spec): menu.addItem(item(spec, target: target, action: action))
                }
            }
            holder.submenu = menu
            return holder
        }
    }

    static func item(_ spec: MenuItemSpec, target: AnyObject?, action: Selector) -> NSMenuItem {
        let i = NSMenuItem(title: L.s(spec.titleKey), action: action, keyEquivalent: KeyEquivalents.key(spec.shortcut.code) ?? "")
        i.keyEquivalentModifierMask = KeyEquivalents.mask(spec.shortcut.mods)
        i.representedObject = spec.commandId
        i.target = target
        i.isEnabled = spec.enabled
        if let check = spec.check { i.state = check ? .on : .off }
        return i
    }
}
