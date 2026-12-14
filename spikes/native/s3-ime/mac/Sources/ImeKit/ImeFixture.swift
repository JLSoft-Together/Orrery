import AppKit

public struct ImeStep: Codable, Equatable, Sendable {
    public var op: String
    public var text: String?
    public var sel: Int?
    public init(op: String, text: String? = nil, sel: Int? = nil) { self.op = op; self.text = text; self.sel = sel }
    public static func marked(_ s: String) -> ImeStep { ImeStep(op: "setMarked", text: s, sel: s.utf16.count) }
    public static func insert(_ s: String) -> ImeStep { ImeStep(op: "insert", text: s) }
    public static let unmark = ImeStep(op: "unmark")
    public static func command(_ s: String) -> ImeStep { ImeStep(op: "command", text: s) }
    public static let blur = ImeStep(op: "blur")
}

public struct ImeExpect: Codable, Equatable, Sendable {
    public var text: String
    public var terminal: String
}

public struct ImeFixture: Codable, Sendable {
    public var name: String
    public var mode: VietMode
    public var note: String
    public var keys: [String]
    public var steps: [ImeStep]
    public var expect: ImeExpect
}

public enum ImeSession {
    public static let space = "<SP>", enter = "<CR>", enterConsumed = "<CRC>", backspace = "<BS>"
    public static let switchCommit = "<SWITCH>", switchUnmark = "<SWITCHU>", blur = "<BLUR>"

    public static func tokens(of text: String, mode: VietMode, toneAtEnd: Bool = true) -> [String] {
        var out: [String] = []
        var word: [String] = []
        var tone: String?
        func flush() {
            out += word
            if let t = tone { out.append(t) }
            word = []; tone = nil
        }
        for ch in text {
            if ch == " " { flush(); out.append(space) }
            else if ch == "\n" { flush(); out.append(enter) }
            else if ch.isLetter {
                let (letters, t) = VietTyping.keys(for: ch, mode: mode)
                word += letters
                if let t {
                    if toneAtEnd { tone = t } else { word.append(t) }
                }
            } else { flush(); out.append(String(ch)) }
        }
        flush()
        return out
    }

    public static func steps(for keys: [String], mode: VietMode) -> [ImeStep] {
        var steps: [ImeStep] = []
        var w = VietWord(mode: mode)
        func commit(_ closing: ImeStep?) {
            if !w.isEmpty { steps.append(.insert(w.text)) }
            w = VietWord(mode: mode)
            if let c = closing { steps.append(c) }
        }
        for k in keys {
            switch k {
            case space: commit(.insert(" "))
            case enter: commit(.command("insertNewline:"))
            case enterConsumed: if w.isEmpty { steps.append(.command("insertNewline:")) } else { commit(nil) }
            case backspace:
                if w.isEmpty { steps.append(.command("deleteBackward:")) }
                else {
                    _ = w.backspace()
                    steps.append(.marked(w.text))
                }
            case switchCommit: commit(nil)
            case switchUnmark:
                if !w.isEmpty { steps.append(.unmark) }
                w = VietWord(mode: mode)
            case blur:
                if !w.isEmpty { steps.append(.blur) }
                w = VietWord(mode: mode)
            default:
                let ch = Character(k)
                if ch.isLetter || ch.isNumber && mode == .vni {
                    w.press(ch)
                    steps.append(.marked(w.text))
                } else {
                    commit(.insert(k))
                }
            }
        }
        return steps
    }

    public static func expectation(of steps: [ImeStep]) -> ImeExpect {
        var text = "", term = "", pending = ""
        for s in steps {
            switch s.op {
            case "setMarked": pending = s.text ?? ""
            case "unmark", "blur": text += pending; term += pending; pending = ""
            case "insert": pending = ""; text += s.text ?? ""; term += s.text ?? ""
            case "command":
                if s.text == "insertNewline:" { text += "\n"; term += "\r" }
                else if s.text == "deleteBackward:" { if !text.isEmpty { text.removeLast() }; term += "\u{7f}" }
            default: break
            }
        }
        return ImeExpect(text: text.precomposedStringWithCanonicalMapping, terminal: term.precomposedStringWithCanonicalMapping)
    }

    public static func makeFixture(name: String, mode: VietMode, note: String, keys: [String]) -> ImeFixture {
        let steps = steps(for: keys, mode: mode)
        return ImeFixture(name: name, mode: mode, note: note, keys: keys, steps: steps, expect: expectation(of: steps))
    }
}

public enum ImeReplay {
    public static let none = NSRange(location: NSNotFound, length: 0)

    @MainActor
    public static func play(_ steps: [ImeStep], on client: NSTextInputClient, blur: () -> Void = {}, afterStep: (ImeStep) -> Void = { _ in }) {
        for s in steps {
            switch s.op {
            case "setMarked":
                let t = s.text ?? ""
                client.setMarkedText(t, selectedRange: NSRange(location: s.sel ?? t.utf16.count, length: 0), replacementRange: none)
            case "insert": client.insertText(s.text ?? "", replacementRange: none)
            case "unmark": client.unmarkText()
            case "blur": blur()
            case "command": client.doCommand(by: Selector(s.text ?? ""))
            default: break
            }
            afterStep(s)
        }
    }

    public static func load(_ url: URL) throws -> ImeFixture {
        try JSONDecoder().decode(ImeFixture.self, from: Data(contentsOf: url))
    }

    public static func write(_ f: ImeFixture, to dir: URL) throws {
        let enc = JSONEncoder()
        enc.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
        try enc.encode(f).write(to: dir.appendingPathComponent("\(f.name).ime.json"))
    }
}
