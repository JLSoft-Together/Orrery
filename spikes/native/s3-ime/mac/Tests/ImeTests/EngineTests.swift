import XCTest
@testable import ImeKit

final class EngineTests: XCTestCase {
    func word(_ keys: String, _ mode: VietMode) -> String {
        VietWord.compose(Array(keys), mode: mode)
    }

    func testBasicTelex() {
        XCTAssertEqual(word("vieetj", .telex), "việt")
        XCTAssertEqual(word("toans", .telex), "toán")
        XCTAssertEqual(word("hoaf", .telex), "hoà")
        XCTAssertEqual(word("duwowcj", .telex), "dược")
        XCTAssertEqual(word("ddaats", .telex), "đất")
        XCTAssertEqual(word("nguwowif", .telex), "người")
        XCTAssertEqual(word("quyeets", .telex), "quyết")
        XCTAssertEqual(word("giaos", .telex), "giáo")
        XCTAssertEqual(word("Tieesng", .telex), "Tiếng")
    }

    func testBasicVni() {
        XCTAssertEqual(word("vie6t5", .vni), "việt")
        XCTAssertEqual(word("toan1", .vni), "toán")
        XCTAssertEqual(word("d9u7o7c5", .vni), "được")
        XCTAssertEqual(word("ngu7o7i2", .vni), "người")
        XCTAssertEqual(word("d9a61t", .vni), "đất")
    }

    func testRetoneAndLiteral() {
        XCTAssertEqual(word("toansr", .telex), "toản")
        XCTAssertEqual(word("toansrj", .telex), "toạn")
        XCTAssertEqual(word("ass", .telex), "as")
        XCTAssertEqual(word("azz", .telex), "azz")
        XCTAssertEqual(word("w", .telex), "ư")
        XCTAssertEqual(word("toan13", .vni), "toản")
    }

    func testBackspaceRecomputes() {
        var w = VietWord(mode: .telex)
        for k in "vieetj" { w.press(k) }
        XCTAssertEqual(w.text, "việt")
        _ = w.backspace()
        XCTAssertEqual(w.text, "viêt")
        _ = w.backspace()
        XCTAssertEqual(w.text, "viê")
    }

    func testCorpusRoundTripAllVariants() {
        for mode in [VietMode.telex, .vni] {
            for toneAtEnd in [true, false] {
                let text = VietCorpus.words.joined(separator: " ")
                let keys = ImeSession.tokens(of: text, mode: mode, toneAtEnd: toneAtEnd)
                var out = "", w = VietWord(mode: mode)
                for k in keys {
                    if k == ImeSession.space { out += w.text + " "; w = VietWord(mode: mode) }
                    else { w.press(Character(k)) }
                }
                out += w.text
                XCTAssertEqual(out, nfc(text), "\(mode) toneAtEnd=\(toneAtEnd)")
            }
        }
    }
}
