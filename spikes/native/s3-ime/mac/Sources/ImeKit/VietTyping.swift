import Foundation

public enum VietTyping {
    public static func keys(for ch: Character, mode: VietMode) -> ([String], String?) {
        let isUpper = ch.isUppercase
        let nfd = String(ch).lowercased().decomposedStringWithCanonicalMapping
        var base: Character = " "
        var circ = false, breve = false, horn = false, tone = 0
        for (i, u) in nfd.unicodeScalars.enumerated() {
            switch u.value {
            case 0x302: circ = true
            case 0x306: breve = true
            case 0x31B: horn = true
            case 0x301: tone = 1
            case 0x300: tone = 2
            case 0x309: tone = 3
            case 0x303: tone = 4
            case 0x323: tone = 5
            default: if i == 0 { base = Character(u) }
            }
        }
        if ch == "đ" || ch == "Đ" { base = "d" }
        let bar = ch == "đ" || ch == "Đ"
        let b = isUpper ? Character(String(base).uppercased()) : base
        var out = [String(b)]
        switch mode {
        case .telex:
            if bar { out.append("d") }
            if circ { out.append(String(base)) }
            if breve || horn { out.append("w") }
        case .vni:
            if bar { out.append("9") }
            if circ { out.append("6") }
            if horn { out.append("7") }
            if breve { out.append("8") }
        }
        let toneKey: String? = tone == 0 ? nil : (mode == .telex ? String(Array("sfrxj")[tone - 1]) : String(tone))
        return (out, toneKey)
    }
}
