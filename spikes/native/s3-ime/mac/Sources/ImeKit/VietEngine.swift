import Foundation

public enum VietMode: String, Codable, Sendable { case telex, vni }

public struct VietWord: Sendable {
    enum Mod { case none, circ, breve, horn, bar }
    struct Unit { var letter: Character; var upper: Bool; var mod: Mod = .none }

    public let mode: VietMode
    var units: [Unit] = []
    var tone = 0
    public private(set) var keys: [Character] = []

    public init(mode: VietMode) { self.mode = mode }

    public var isEmpty: Bool { keys.isEmpty }

    static let vowels: Set<Character> = ["a", "e", "i", "o", "u", "y"]
    static let telexTone: [Character: Int] = ["s": 1, "f": 2, "r": 3, "x": 4, "j": 5]
    static let vniTone: [Character: Int] = ["1": 1, "2": 2, "3": 3, "4": 4, "5": 5]

    public static func compose(_ keys: [Character], mode: VietMode) -> String {
        var w = VietWord(mode: mode)
        for k in keys { w.press(k) }
        return w.text
    }

    public mutating func press(_ ch: Character) {
        keys.append(ch)
        let lower = Character(ch.lowercased())
        let upper = ch.isUppercase
        switch mode {
        case .telex: pressTelex(ch, lower, upper)
        case .vni: pressVni(ch, lower, upper)
        }
    }

    public mutating func backspace() -> Bool {
        guard !keys.isEmpty else { return false }
        let rest = Array(keys.dropLast())
        var w = VietWord(mode: mode)
        for k in rest { w.press(k) }
        self = w
        return true
    }

    private var hasVowel: Bool { units.contains { Self.vowels.contains($0.letter) } }

    private mutating func literal(_ ch: Character, _ lower: Character, _ upper: Bool) {
        units.append(Unit(letter: lower, upper: upper))
    }

    private func lastIndex(of letters: Set<Character>, mod: Mod) -> Int? {
        var i = units.count - 1
        while i >= 0 {
            let u = units[i]
            if letters.contains(u.letter) && u.mod == mod { return i }
            if Self.vowels.contains(u.letter) { return nil }
            i -= 1
        }
        return nil
    }

    private func nucleusIndex(of letters: Set<Character>) -> Int? {
        var i = units.count - 1
        while i >= 0 {
            let u = units[i]
            if letters.contains(u.letter) { return i }
            if Self.vowels.contains(u.letter) { return nil }
            i -= 1
        }
        return nil
    }

    private mutating func setTone(_ t: Int, _ ch: Character, _ lower: Character, _ upper: Bool) {
        guard hasVowel else { return literal(ch, lower, upper) }
        if tone == t { tone = 0; literal(ch, lower, upper) } else { tone = t }
    }

    private mutating func applyMod(_ mod: Mod, letters: Set<Character>, _ ch: Character, _ lower: Character, _ upper: Bool) {
        if let i = nucleusIndex(of: letters) {
            if units[i].mod == mod {
                units[i].mod = .none
                literal(ch, lower, upper)
            } else if mod == .horn, units[i].letter == "o", i > 0, units[i - 1].letter == "u", units[i - 1].mod == .none {
                units[i].mod = .horn
                units[i - 1].mod = .horn
            } else if mod == .horn, units[i].letter == "u", i + 1 < units.count, units[i + 1].letter == "o", units[i + 1].mod == .none {
                units[i].mod = .horn
                units[i + 1].mod = .horn
            } else {
                units[i].mod = mod
            }
        } else {
            literal(ch, lower, upper)
        }
    }

    private mutating func pressTelex(_ ch: Character, _ lower: Character, _ upper: Bool) {
        if let t = Self.telexTone[lower] { return setTone(t, ch, lower, upper) }
        switch lower {
        case "z":
            if tone != 0 { tone = 0 } else { literal(ch, lower, upper) }
        case "d":
            if let last = units.last, last.letter == "d", last.mod == .none {
                units[units.count - 1].mod = .bar
            } else if let last = units.last, last.letter == "d", last.mod == .bar {
                units[units.count - 1].mod = .none
                literal(ch, lower, upper)
            } else {
                literal(ch, lower, upper)
            }
        case "a", "e", "o":
            if let i = lastIndex(of: [lower], mod: .none) {
                units[i].mod = .circ
            } else if let i = lastIndex(of: [lower], mod: .circ) {
                units[i].mod = .none
                literal(ch, lower, upper)
            } else {
                literal(ch, lower, upper)
            }
        case "w":
            if units.isEmpty {
                units.append(Unit(letter: "u", upper: upper, mod: .horn))
            } else if let i = nucleusIndex(of: ["a", "o", "u"]) {
                let l = units[i].letter
                applyMod(l == "a" ? .breve : .horn, letters: ["a", "o", "u"], ch, lower, upper)
            } else {
                literal(ch, lower, upper)
            }
        default:
            literal(ch, lower, upper)
        }
    }

    private mutating func pressVni(_ ch: Character, _ lower: Character, _ upper: Bool) {
        if let t = Self.vniTone[lower] { return setTone(t, ch, lower, upper) }
        switch lower {
        case "0":
            if tone != 0 { tone = 0 } else { literal(ch, lower, upper) }
        case "6": applyMod(.circ, letters: ["a", "e", "o"], ch, lower, upper)
        case "7": applyMod(.horn, letters: ["o", "u"], ch, lower, upper)
        case "8": applyMod(.breve, letters: ["a"], ch, lower, upper)
        case "9":
            if let i = units.lastIndex(where: { $0.letter == "d" && $0.mod == .none }) { units[i].mod = .bar }
            else if let i = units.lastIndex(where: { $0.letter == "d" && $0.mod == .bar }) {
                units[i].mod = .none
                literal(ch, lower, upper)
            } else { literal(ch, lower, upper) }
        default:
            literal(ch, lower, upper)
        }
    }

    private func toneIndex() -> Int? {
        var end = units.count - 1
        while end >= 0, !Self.vowels.contains(units[end].letter) { end -= 1 }
        guard end >= 0 else { return nil }
        var start = end
        while start > 0, Self.vowels.contains(units[start - 1].letter) { start -= 1 }
        let coda = end < units.count - 1
        if start > 0, units[start].letter == "u", units[start - 1].letter == "q", start < end { start += 1 }
        else if start > 0, units[start].letter == "i", units[start - 1].letter == "g", start < end { start += 1 }
        let idx = Array(start...end)
        if let d = idx.last(where: { units[$0].mod == .circ || units[$0].mod == .horn || units[$0].mod == .breve }) { return d }
        if idx.count == 1 { return idx[0] }
        if idx.count >= 3 { return idx[1] }
        let pair = String(units[idx[0]].letter) + String(units[idx[1]].letter)
        if coda { return idx[1] }
        if ["oa", "oe", "uy"].contains(pair) { return idx[1] }
        return idx[0]
    }

    private static let toneMarks: [Int: String] = [1: "\u{0301}", 2: "\u{0300}", 3: "\u{0309}", 4: "\u{0303}", 5: "\u{0323}"]

    public var text: String {
        let ti = tone > 0 ? toneIndex() : nil
        var out = ""
        for (i, u) in units.enumerated() {
            var s: String
            if u.mod == .bar { s = "đ" }
            else {
                s = String(u.letter)
                switch u.mod {
                case .circ: s += "\u{0302}"
                case .breve: s += "\u{0306}"
                case .horn: s += "\u{031B}"
                default: break
                }
                if i == ti, let m = Self.toneMarks[tone] { s += m }
            }
            if u.upper { s = s.uppercased() }
            out += s
        }
        return out.precomposedStringWithCanonicalMapping
    }
}
