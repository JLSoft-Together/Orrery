import Foundation

public enum FixtureSet {
    static func typed(_ text: String, _ mode: VietMode, toneAtEnd: Bool = true) -> [String] {
        ImeSession.tokens(of: text, mode: mode, toneAtEnd: toneAtEnd)
    }

    public static func all() -> [ImeFixture] {
        var out: [ImeFixture] = []
        let S = ImeSession.self
        for mode in [VietMode.telex, .vni] {
            let m = mode.rawValue
            out.append(S.makeFixture(name: "\(m)-sentence", mode: mode, note: "S3 mac kich ban 1: cau mau, dau go cuoi tu", keys: typed(VietCorpus.sentence + " ", mode)))
            out.append(S.makeFixture(name: "\(m)-sentence-tone-mid", mode: mode, note: "dau go ngay sau nguyen am", keys: typed(VietCorpus.sentence + " ", mode, toneAtEnd: false)))
            out.append(S.makeFixture(name: "\(m)-corpus-200", mode: mode, note: "200 tu, moi tu 1 lan commit bang space", keys: typed(VietCorpus.words200().joined(separator: " ") + " ", mode)))
        }
        let t = VietMode.telex, v = VietMode.vni
        out.append(S.makeFixture(name: "telex-retone-mid-word", mode: t, note: "doi dau giua tu: toans -> r -> j", keys: ["t", "o", "a", "n", "s", "r", "j", S.space, "v", "i", "e", "e", "t", "j", "s", "x", S.space]))
        out.append(S.makeFixture(name: "vni-retone-mid-word", mode: v, note: "doi dau giua tu: toan1 -> 3 -> 5", keys: ["t", "o", "a", "n", "1", "3", "5", S.space, "v", "i", "e", "6", "t", "5", "1", "4", S.space]))
        out.append(S.makeFixture(name: "telex-backspace-composing", mode: t, note: "backspace trong composition: setMarked ngan di, het thi setMarked rong", keys: ["v", "i", "e", "e", "t", "j", S.backspace, S.backspace, "t", S.backspace, S.backspace, S.backspace, S.backspace, S.backspace, "x", "i", "n", S.space, "c", "h", "a", "o", S.space]))
        out.append(S.makeFixture(name: "telex-backspace-committed", mode: t, note: "backspace sau commit xoa ky tu da chot (deleteBackward:)", keys: ["x", "i", "n", S.space, "c", "h", "a", "o", S.space, S.backspace, S.backspace, "n", "a", "y", S.space]))
        out.append(S.makeFixture(name: "telex-enter-forwarded", mode: t, note: "Enter khi dang composing: IME commit roi chuyen Enter xuong client (insertText + insertNewline:)", keys: ["x", "i", "n", S.enter, "c", "h", "a", "o", S.enter]))
        out.append(S.makeFixture(name: "telex-enter-consumed", mode: t, note: "Enter khi dang composing: IME nuot Enter (chi insertText), Enter thu 2 la that", keys: ["x", "i", "n", S.enterConsumed, "c", "h", "a", "o", S.enterConsumed, S.enter]))
        out.append(S.makeFixture(name: "telex-switch-source-commit", mode: t, note: "doi bo go giua chung, IME commit bang insertText", keys: ["v", "i", "e", "e", "t", "j", S.switchCommit, "n", "a", "m", S.space]))
        out.append(S.makeFixture(name: "telex-switch-source-unmark", mode: t, note: "doi bo go giua chung, IME goi unmarkText (chu dang hien phai duoc chot)", keys: ["v", "i", "e", "e", "t", "j", S.switchUnmark, "n", "a", "m", S.space]))
        out.append(S.makeFixture(name: "vni-switch-source-unmark", mode: v, note: "nhu tren, VNI", keys: ["t", "o", "a", "1", "n", S.switchUnmark, "d", "9", "i", S.space]))
        out.append(S.makeFixture(name: "telex-blur-while-composing", mode: t, note: "mat focus giua luc soan: chu phai duoc chot", keys: ["v", "i", "e", "e", "t", "j", S.blur]))
        out.append(S.makeFixture(name: "telex-literal-keys", mode: t, note: "go lap phim dau (ss) ra chu s, w dau tu ra u horn, zz", keys: ["a", "s", "s", S.space, "w", S.space, "u", "w", "o", "w", "n", "g", S.space, "a", "z", "z", S.space]))
        return out
    }
}
