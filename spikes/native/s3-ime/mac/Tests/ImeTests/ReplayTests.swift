import AppKit
import SwiftTerm
import XCTest
@testable import ImeKit

@MainActor
final class ReplayTests: XCTestCase {
    static let fixtureDir = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent().appendingPathComponent("fixtures")

    func testWriteFixturesWhenAsked() throws {
        guard ProcessInfo.processInfo.environment["S3_WRITE_FIXTURES"] != nil else { throw XCTSkip("set S3_WRITE_FIXTURES=1") }
        try FileManager.default.createDirectory(at: Self.fixtureDir, withIntermediateDirectories: true)
        for f in FixtureSet.all() { try ImeReplay.write(f, to: Self.fixtureDir) }
    }

    func loadAll() throws -> [ImeFixture] {
        let urls = try FileManager.default.contentsOfDirectory(at: Self.fixtureDir, includingPropertiesForKeys: nil).filter { $0.lastPathComponent.hasSuffix(".ime.json") }.sorted { $0.path < $1.path }
        XCTAssertGreaterThanOrEqual(urls.count, 17)
        return try urls.map(ImeReplay.load)
    }

    func testFixturesMatchEngine() throws {
        let files = try loadAll()
        let fresh = Dictionary(uniqueKeysWithValues: FixtureSet.all().map { ($0.name, $0) })
        XCTAssertEqual(files.count, fresh.count)
        for f in files {
            let g = try XCTUnwrap(fresh[f.name], f.name)
            XCTAssertEqual(f.steps, g.steps, f.name)
            XCTAssertEqual(f.expect, g.expect, f.name)
            XCTAssertEqual(ImeSession.steps(for: f.keys, mode: f.mode), f.steps, f.name)
        }
    }

    func testReplayTerminal() throws {
        let rig = Rig()
        for f in try loadAll() {
            rig.reset()
            rig.focusTerm()
            ImeReplay.play(f.steps, on: rig.term, blur: { rig.blur() })
            XCTAssertFalse(rig.term.hasMarkedText(), f.name)
            XCTAssertEqual(nfc(rig.rec.string), f.expect.terminal, f.name)
            rig.focusTerm()
        }
    }

    func testReplayTextView() throws {
        let rig = Rig()
        for f in try loadAll() {
            rig.reset()
            rig.focusTextView()
            ImeReplay.play(f.steps, on: rig.textView, blur: { rig.blur() })
            if !f.steps.contains(where: { $0.op == "blur" }) { XCTAssertFalse(rig.textView.hasMarkedText(), f.name) }
            XCTAssertEqual(nfc(rig.textView.string), f.expect.text, f.name)
            rig.focusTextView()
        }
    }

    func testReplayTextField() throws {
        let rig = Rig()
        for f in try loadAll() where !f.steps.contains(where: { $0.op == "command" && $0.text == "insertNewline:" }) {
            rig.reset()
            let client = rig.focusField()
            ImeReplay.play(f.steps, on: client, blur: { rig.blur() })
            if f.steps.contains(where: { $0.op == "blur" }) { rig.pump() }
            XCTAssertEqual(nfc(rig.field.stringValue), f.expect.text, f.name)
        }
    }

    func testSentenceTwentyTimesAllTargets() throws {
        let rig = Rig()
        for mode in [VietMode.telex, .vni] {
            let f = ImeSession.makeFixture(name: "x20", mode: mode, note: "", keys: ImeSession.tokens(of: VietCorpus.sentence + " ", mode: mode))
            let want = nfc(String(repeating: VietCorpus.sentence + " ", count: 20))
            rig.reset(); rig.focusTerm()
            for _ in 0..<20 { ImeReplay.play(f.steps, on: rig.term) }
            XCTAssertEqual(nfc(rig.rec.string), want, "term \(mode)")
            rig.focusTextView()
            for _ in 0..<20 { ImeReplay.play(f.steps, on: rig.textView) }
            XCTAssertEqual(nfc(rig.textView.string), want, "textview \(mode)")
            let c = rig.focusField()
            for _ in 0..<20 { ImeReplay.play(f.steps, on: c) }
            XCTAssertEqual(nfc(rig.field.stringValue), want, "field \(mode)")
        }
    }
}
