import XCTest
@testable import OrreryUI

final class SyntaxTests: XCTestCase {
    func kinds(_ line: String, _ lang: SyntaxLanguage, state: UInt8 = 0) -> [String: SyntaxKind] {
        let b = Array(line.utf8)
        var out: [String: SyntaxKind] = [:]
        for s in SyntaxTokenizer.tokenize(line, lang, state: state).spans {
            out[String(decoding: b[s.start..<s.end], as: UTF8.self)] = s.kind
        }
        return out
    }

    func testDetectsLanguages() {
        XCTAssertEqual(SyntaxLanguage.detect(path: "a/b.swift"), .swift)
        XCTAssertEqual(SyntaxLanguage.detect(path: "build.gradle.kts"), .kotlin)
        XCTAssertEqual(SyntaxLanguage.detect(path: "x.RS"), .rust)
        XCTAssertEqual(SyntaxLanguage.detect(path: "x.tsx"), .typescript)
        XCTAssertEqual(SyntaxLanguage.detect(path: "x.mjs"), .javascript)
        XCTAssertEqual(SyntaxLanguage.detect(path: "Localizable.xcstrings"), .json)
        XCTAssertEqual(SyntaxLanguage.detect(path: "README.md"), .markdown)
        XCTAssertEqual(SyntaxLanguage.detect(path: "ci.yml"), .yaml)
        XCTAssertNil(SyntaxLanguage.detect(path: "Makefile"))
    }

    func testSwiftTokens() {
        let k = kinds("public func load(_ id: Int) -> String { let s = \"a\\\"b\" // done", .swift)
        XCTAssertEqual(k["public"], .keyword)
        XCTAssertEqual(k["func"], .keyword)
        XCTAssertEqual(k["load"], .function)
        XCTAssertEqual(k["Int"], .type)
        XCTAssertEqual(k["\"a\\\"b\""], .string)
        XCTAssertEqual(k["// done"], .comment)
        XCTAssertEqual(kinds("@MainActor final class A", .swift)["@MainActor"], .keyword)
        XCTAssertEqual(kinds("let x = 0x1F + 3.5", .swift)["0x1F"], .number)
    }

    func testMultiLineStatesCarryAcrossLines() {
        let lines = ["let a = 1 /* start", "still comment", "end */ let b = 2", "let s = \"\"\"", "text", "\"\"\""]
        XCTAssertEqual(SyntaxTokenizer.states(lines, .swift), [0, 1, 1, 0, 2, 2])
        XCTAssertEqual(kinds("end */ let b = 2", .swift, state: 1)["let"], .keyword)
        XCTAssertEqual(SyntaxTokenizer.states(["const t = `a", "b`", "x"], .typescript), [0, 4, 0])
    }

    func testRustAndKotlin() {
        let r = kinds("fn main() { println!(\"hi\"); let c = 'x'; let l: &'a str; }", .rust)
        XCTAssertEqual(r["fn"], .keyword)
        XCTAssertEqual(r["println"], .function)
        XCTAssertEqual(r["'x'"], .string)
        XCTAssertEqual(kinds("val name: String = \"a\"", .kotlin)["val"], .keyword)
    }

    func testDataLanguages() {
        let j = kinds("  \"name\": \"orrery\", \"n\": -12.5, \"ok\": true", .json)
        XCTAssertEqual(j["\"name\""], .key)
        XCTAssertEqual(j["\"orrery\""], .string)
        XCTAssertEqual(j["-12.5"], .number)
        XCTAssertEqual(j["true"], .keyword)
        let y = kinds("  - name: \"build\" # step", .yaml)
        XCTAssertEqual(y["name"], .key)
        XCTAssertEqual(y["\"build\""], .string)
        XCTAssertEqual(y["# step"], .comment)
        XCTAssertEqual(kinds("on: true", .yaml)["true"], .keyword)
        XCTAssertEqual(SyntaxTokenizer.states(["# Title", "```swift", "let x", "```", "text"], .markdown), [0, 0, 3, 3, 0])
        XCTAssertEqual(kinds("# Title", .markdown)["# Title"], .keyword)
        XCTAssertEqual(kinds("- use `rg` here", .markdown)["`rg`"], .string)
    }

    func testSpansAreOrderedAndInBounds() {
        for lang in SyntaxLanguage.allCases {
            for line in ["", "\"unterminated", "/* open", "a 'b' `c` \"d\" 1 # e // f", "é = \"ü\" // ñ"] {
                let spans = SyntaxTokenizer.tokenize(line, lang).spans
                var pos = 0
                for s in spans {
                    XCTAssertGreaterThanOrEqual(s.start, pos)
                    XCTAssertLessThanOrEqual(s.end, line.utf8.count)
                    pos = s.end
                }
            }
        }
        let a = SyntaxHighlight.attributed("é = \"ü\" // ñ", language: .swift, state: 0, palette: .dark)
        XCTAssertEqual(String(a.characters), "é = \"ü\" // ñ")
    }

    func testTwoMegabyteStateScanIsFast() {
        let line = "    let value = compute(\"key\", 42) /* note */ // tail"
        let lines = Array(repeating: line, count: 2 * 1024 * 1024 / line.utf8.count)
        let start = Date()
        let states = SyntaxTokenizer.states(lines, .swift)
        XCTAssertEqual(states.count, lines.count)
        XCTAssertLessThan(Date().timeIntervalSince(start), 3)
        XCTAssertTrue(SyntaxTokenizer.tokenize(String(repeating: "a", count: 5000), .swift).spans.isEmpty)
    }

    func testSyntaxColorsReadableOnCodeSurfaces() {
        for id in ThemeId.allCases {
            let p = id.palette
            for c in p.syntax.all {
                XCTAssertGreaterThanOrEqual(RGBA.contrast(c, p.sunken), 4.5, "\(id)")
                XCTAssertGreaterThanOrEqual(RGBA.contrast(c, p.surface), 4.5, "\(id)")
            }
        }
    }

    func testSplitClampAndKeys() {
        XCTAssertEqual(SplitMetrics.clamp(100, total: 1000), 160)
        XCTAssertEqual(SplitMetrics.clamp(220, total: 1000), 220)
        XCTAssertEqual(SplitMetrics.clamp(900, total: 1000), 450)
        XCTAssertEqual(SplitMetrics.clamp(300, total: 200), 160)
        XCTAssertNotEqual(SplitMetrics.widthKey("files"), SplitMetrics.widthKey("changes"))
        XCTAssertEqual(Shortcut("↩", .command).keyEquivalent, .return)
        XCTAssertEqual(Shortcut("↩", .command).display, "⌘↩")
    }
}
