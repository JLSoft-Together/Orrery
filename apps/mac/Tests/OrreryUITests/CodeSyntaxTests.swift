import XCTest
import SwiftUI
import OrreryBridge
@testable import OrreryUI

final class CodeSyntaxTests: XCTestCase {
    static let source = [
        "// Tiếng Việt 😀",
        "fn main() {",
        "    let s = \"xin chào 😀\";",
        "    /* block",
        "       comment */",
        "    let n = 42;",
        "}",
    ]

    func engine(_ lines: [String] = CodeSyntaxTests.source, path: String = "a.rs") -> CodeSyntax {
        CodeSyntax(lines: lines, path: path)!
    }

    func pieces(_ e: CodeSyntax, _ line: Int, _ lines: [String] = CodeSyntaxTests.source) -> [String: SyntaxScope] {
        let u = Array(lines[line].utf16)
        var out: [String: SyntaxScope] = [:]
        for s in e.spans(line: line) { out[String(decoding: u[s.start..<s.end], as: UTF16.self)] = s.scope }
        return out
    }

    func testLanguageNameFromPath() {
        XCTAssertEqual(SyntaxBridge.languageName(path: "/x/a.RS"), "rs")
        XCTAssertEqual(SyntaxBridge.languageName(path: "/x/Makefile"), "makefile")
        XCTAssertNil(SyntaxBridge.languageName(path: "/x/photo.png"))
        XCTAssertNil(CodeSyntax(lines: ["x"], path: "a.unknown"))
    }

    func testSpansAreLineRelativeUtf16WithAstralAndVietnamese() {
        let e = engine()
        XCTAssertEqual(pieces(e, 2)["\"xin chào 😀\""], .string)
        XCTAssertEqual(pieces(e, 2)["let"], .keyword)
        XCTAssertEqual(pieces(e, 5)["42"], .number)
        let c = pieces(e, 0)
        XCTAssertEqual(c["// Tiếng Việt 😀"], .comment)
    }

    func testMultiLineCommentSplitsPerLine() {
        let e = engine()
        XCTAssertEqual(pieces(e, 3)["/* block"], .comment)
        XCTAssertEqual(pieces(e, 4)["       comment */"], .comment)
    }

    func testWindowCacheCoversBlocksBeyondFirst() {
        var lines: [String] = []
        for i in 0..<400 { lines.append("let v\(i) = \"s\(i)\" // c") }
        let e = engine(lines)
        for i in [0, 127, 128, 300, 399] {
            let p = pieces(e, i, lines)
            XCTAssertEqual(p["\"s\(i)\""], .string, "line \(i)")
            XCTAssertEqual(p["// c"], .comment, "line \(i)")
        }
        XCTAssertEqual(e.spans(line: 999), [])
    }

    func testOverLimitIsPlain() {
        let big = [String(repeating: "a", count: 400_001)]
        let e = engine(big)
        XCTAssertTrue(e.isLimited)
        XCTAssertEqual(e.spans(line: 0), [])
        XCTAssertFalse(engine().isLimited)
    }

    func testAttributedColorsFromPaletteAndKeepsText() {
        let p = SyntaxPalette.dark
        let text = "let s = \"é😀\" + x"
        let spans = SyntaxBridge.spans(lang: "rs", text: text, range: NSRange(location: 0, length: text.utf16.count))
        let a = CodeSyntax.attributed(text, spans: spans, palette: p)
        XCTAssertEqual(String(a.characters), text)
        let colors = Set(a.runs.compactMap { $0.foregroundColor })
        XCTAssertTrue(colors.contains(p.keyword.color))
        XCTAssertTrue(colors.contains(p.string.color))
    }

    func testScopeColorMapUsesTokensWithPunctAsWellInk() {
        for id in ThemeId.core {
            let p = id.palette
            XCTAssertEqual(CodeSyntax.color(.punct, p.syntax), p.syntax.punct)
            XCTAssertGreaterThanOrEqual(RGBA.contrast(p.syntax.punct, p.sunken), 4.5, "\(id)")
            XCTAssertGreaterThanOrEqual(RGBA.contrast(p.syntax.variable, p.sunken), 4.5, "\(id)")
        }
        XCTAssertEqual(SyntaxScope.allCases.count, 8)
        let distinct = SyntaxScope.allCases.map { CodeSyntax.color($0, .dark) }
        for (i, c) in distinct.enumerated() { XCTAssertEqual(distinct.firstIndex(of: c), i) }
    }

    func testIncrementalHighlighterEditMatchesFull() {
        let h = IncrementalHighlighter(lang: "rs")
        h.setText("let a = 1;\n// Việt\n")
        let at = "let a = ".utf16.count
        XCTAssertTrue(h.edit(NSRange(location: at, length: 1), replacement: "\"😀\""))
        let full = "let a = \"😀\";\n// Việt\n"
        XCTAssertEqual(h.highlight(NSRange(location: 0, length: full.utf16.count)), SyntaxBridge.spans(lang: "rs", text: full, range: NSRange(location: 0, length: full.utf16.count)))
        XCTAssertFalse(h.edit(NSRange(location: 999, length: 1), replacement: "x"))
    }

    func testMinimapBandsMaxAndTone() {
        let rows = (0..<1000).map { MinimapRow(length: $0 % 120, tone: $0 == 500 ? .added : .plain) }
        let bands = MinimapModel.bands(rows)
        XCTAssertLessThanOrEqual(bands.count, MinimapModel.maxBands)
        XCTAssertEqual(bands.reduce(0) { $0 + $1.count }, 1000)
        XCTAssertEqual(bands.filter { $0.tone == .added }.count, 1)
        XCTAssertTrue(bands.allSatisfy { (0...1).contains($0.weight) })
        XCTAssertEqual(MinimapModel.bands(Array(rows.prefix(10))).count, 10)
        XCTAssertEqual(MinimapModel.bands([]), [])
    }

    func testMinimapSeekAndVisible() {
        XCTAssertEqual(MinimapModel.line(atFraction: 0.5, count: 1000), 500)
        XCTAssertEqual(MinimapModel.line(atFraction: 2, count: 1000), 999)
        XCTAssertEqual(MinimapModel.line(atFraction: -1, count: 1000), 0)
        XCTAssertEqual(MinimapModel.visible(top: 10, viewportHeight: 180, rowHeight: 18, count: 1000), 10..<20)
        XCTAssertEqual(MinimapModel.visible(top: 995, viewportHeight: 180, rowHeight: 18, count: 1000), 995..<1000)
        XCTAssertEqual(MinimapModel.visible(top: 0, viewportHeight: 100, rowHeight: 18, count: 0), 0..<0)
    }

    func testStringsExistInBothLanguages() {
        for lang in [AppLanguage.en, .vi] {
            L.language = lang
            XCTAssertNotEqual(L.s("files.plain"), "files.plain")
            XCTAssertNotEqual(L.s("code.minimap"), "code.minimap")
        }
        L.language = .en
    }
}
