import AppKit
import XCTest
import os
@testable import EditorKit

@MainActor
final class BenchTests: XCTestCase {
    private let none = NSRange(location: NSNotFound, length: 0)
    private let csv = Csv.shared
    private let signposter = OSSignposter(subsystem: "dev.ccm.spike.s7", category: "bench")

    private func frameTick(_ e: EditorView, _ w: NSWindow) {
        e.scrollView.layoutSubtreeIfNeeded()
        w.displayIfNeeded()
        e.scrollView.verticalRulerView?.displayIfNeeded()
    }

    func testS1OpenLargeFile() {
        let (text, source) = Corpus.tsText(lines: 20_000)
        var toText: [Double] = []
        var toHighlight: [Double] = []
        for _ in 0..<5 {
            let t0 = nowMs()
            let (e, w) = Harness.makeEditor(text: "")
            let tSetup = nowMs()
            let s = signposter.beginInterval("open")
            e.load(text: text)
            frameTick(e, w)
            let t1 = nowMs()
            toText.append(t1 - tSetup)
            e.startBackgroundStatePass()
            var applied = false
            e.onHighlightApplied = { applied = true }
            e.highlightVisible(sync: false)
            XCTAssertTrue(Harness.waitUntil { applied })
            let t2 = nowMs()
            toHighlight.append(t2 - t1)
            signposter.endInterval("open", s)
            XCTAssertNotNil(e.layoutManager.textViewportLayoutController.viewportRange)
            XCTAssertEqual(e.engine.lineCount, text.utf16.filter { $0 == 10 }.count + 1)
            _ = t0
            w.close()
        }
        csv.add("1.open20k", "to_text_median", Harness.percentile(toText, 0.5), "ms", note: source)
        csv.add("1.open20k", "to_text_max", toText.max() ?? 0, "ms")
        csv.add("1.open20k", "highlight_after_text_median", Harness.percentile(toHighlight, 0.5), "ms")
        csv.add("1.open20k", "highlight_after_text_max", toHighlight.max() ?? 0, "ms")
    }

    private var lastInsertSamples: [Double] = []
    private var lastTickSamples: [Double] = []

    private func typingRun(label: String, text: String, chars: [String]) -> [Double] {
        let (e, w) = Harness.makeEditor(text: text)
        e.startBackgroundStatePass()
        Harness.settle(e, w)
        e.scrollTo(line: 10_000)
        Harness.settle(e, w)
        e.highlightVisible(sync: true)
        Harness.pump(0.3)
        let mid = e.engine.lineStart(10_020)
        e.textView.setSelectedRange(NSRange(location: mid, length: 0))
        var samples: [Double] = []
        lastInsertSamples = []
        lastTickSamples = []
        for i in 0..<400 {
            let ch = chars[i % chars.count]
            let t0 = nowMs()
            e.textView.insertText(ch, replacementRange: none)
            let t1 = nowMs()
            frameTick(e, w)
            let t2 = nowMs()
            lastInsertSamples.append(t1 - t0)
            lastTickSamples.append(t2 - t1)
            samples.append(t2 - t0)
        }
        XCTAssertEqual(e.engine.snapshotString(), e.textView.string)
        w.close()
        return samples
    }

    func testS2TypingMidFile() {
        let (text, source) = Corpus.tsText(lines: 20_000)
        let plain = typingRun(label: "plain", text: text, chars: ["a", "b", "c", " ", "d", "e", "(", ")", ";", "f"])
        csv.add("2.typing", "plain_p50", Harness.percentile(plain, 0.5), "ms", note: source)
        csv.add("2.typing", "plain_p95", Harness.percentile(plain, 0.95), "ms")
        csv.add("2.typing", "plain_max", plain.max() ?? 0, "ms")
        csv.add("2.typing", "plain_insert_only_p95", Harness.percentile(lastInsertSamples, 0.95), "ms")
        csv.add("2.typing", "plain_layout_draw_p95", Harness.percentile(lastTickSamples, 0.95), "ms")
        let newline = typingRun(label: "newline", text: text, chars: ["a", "b", "c", "d", "\n", "e", "f", "g", "h", "i"])
        csv.add("2.typing", "with_newline_p50", Harness.percentile(newline, 0.5), "ms")
        csv.add("2.typing", "with_newline_p95", Harness.percentile(newline, 0.95), "ms")
        csv.add("2.typing", "with_newline_max", newline.max() ?? 0, "ms")
        let comment = typingRun(label: "comment", text: text, chars: ["/", "*", " ", "x", " ", "*", "/", "y", "z", "q"])
        csv.add("2.typing", "open_close_comment_p50", Harness.percentile(comment, 0.5), "ms")
        csv.add("2.typing", "open_close_comment_p95", Harness.percentile(comment, 0.95), "ms")
        csv.add("2.typing", "open_close_comment_max", comment.max() ?? 0, "ms")
        #if QA
        XCTAssertLessThan(Harness.percentile(plain, 0.95), 16)
        XCTAssertLessThan(Harness.percentile(newline, 0.95), 16)
        XCTAssertLessThan(Harness.percentile(comment, 0.95), 16)
        #else
        XCTAssertLessThan(Harness.percentile(plain, 0.95), 40)
        #endif
    }

    func testS3FastScroll() {
        let (text, source) = Corpus.tsText(lines: 20_000)
        let (e, w) = Harness.makeEditor(text: text)
        e.startBackgroundStatePass()
        Harness.settle(e, w)
        e.highlightVisible(sync: true)
        let clip = e.scrollView.contentView
        let docHeight = e.textView.frame.height
        let step: CGFloat = 1200
        var y: CGFloat = 0
        var frames: [Double] = []
        let s = signposter.beginInterval("scroll")
        var tLayout: [Double] = []
        var tDisplay: [Double] = []
        var tRun: [Double] = []
        while y < e.textView.frame.height - 700 {
            let t0 = nowMs()
            clip.scroll(to: NSPoint(x: 0, y: y))
            e.scrollView.reflectScrolledClipView(clip)
            e.scrollView.layoutSubtreeIfNeeded()
            let t1 = nowMs()
            w.displayIfNeeded()
            e.scrollView.verticalRulerView?.displayIfNeeded()
            let t2 = nowMs()
            RunLoop.current.run(until: Date())
            let t3 = nowMs()
            tLayout.append(t1 - t0)
            tDisplay.append(t2 - t1)
            tRun.append(t3 - t2)
            frames.append(t3 - t0)
            y += step
        }
        csv.add("3.scroll", "scroll_layout_p95", Harness.percentile(tLayout, 0.95), "ms")
        csv.add("3.scroll", "display_p95", Harness.percentile(tDisplay, 0.95), "ms")
        csv.add("3.scroll", "runloop_highlight_p95", Harness.percentile(tRun, 0.95), "ms")
        csv.add("3.scroll", "final_doc_height", e.textView.frame.height, "px")
        signposter.endInterval("scroll", s)
        csv.add("3.scroll", "frames", Double(frames.count), "count", note: "step \(Int(step))px, docHeight \(Int(docHeight))px, \(source)")
        csv.add("3.scroll", "p50", Harness.percentile(frames, 0.5), "ms")
        csv.add("3.scroll", "p95", Harness.percentile(frames, 0.95), "ms")
        csv.add("3.scroll", "p99", Harness.percentile(frames, 0.99), "ms")
        csv.add("3.scroll", "max", frames.max() ?? 0, "ms")
        csv.add("3.scroll", "frames_over_16.7", Double(frames.filter { $0 > 16.7 }.count), "count")
        csv.add("3.scroll", "frames_over_33", Double(frames.filter { $0 > 33 }.count), "count")
        var small: [Double] = []
        y = 0
        let smallStep: CGFloat = 60
        while y < 20_000 {
            let t0 = nowMs()
            clip.scroll(to: NSPoint(x: 0, y: y))
            e.scrollView.reflectScrolledClipView(clip)
            frameTick(e, w)
            RunLoop.current.run(until: Date())
            small.append(nowMs() - t0)
            y += smallStep
        }
        csv.add("3.scroll", "smooth60px_p95", Harness.percentile(small, 0.95), "ms")
        csv.add("3.scroll", "smooth60px_max", small.max() ?? 0, "ms")
        w.close()
    }

    func testS4ImeStress() {
        let (e, w) = Harness.makeEditor(text: "")
        let tv = e.textView
        let words = ["việt", "nam", "đường", "người", "thương", "quốc", "tiếng", "yêu", "nước", "ngày"]
        var expected = ""
        let t0 = nowMs()
        for round in 0..<200 {
            let word = words[round % words.count]
            var acc = ""
            for ch in word {
                acc.append(ch)
                tv.setMarkedText(acc, selectedRange: NSRange(location: acc.utf16.count, length: 0), replacementRange: none)
            }
            tv.insertText(word, replacementRange: none)
            tv.insertText(" ", replacementRange: none)
            expected += word + " "
        }
        XCTAssertEqual(tv.string, expected)
        XCTAssertEqual(e.engine.snapshotString(), expected)
        csv.add("4.ime", "sim_200_words_ms", nowMs() - t0, "ms", note: "NSTextInputClient marked/insert simulation; manual Telex/VNI QA is the gate")
        w.close()
    }

    func testS5UndoRegexMultiCursor() throws {
        let (text, source) = Corpus.tsText(lines: 20_000)
        let (e, w) = Harness.makeEditor(text: text)
        Harness.settle(e, w)
        let tv = e.textView
        let um = tv.undoManager!
        tv.setSelectedRange(NSRange(location: 100, length: 0))
        for i in 0..<500 {
            um.beginUndoGrouping()
            tv.insertText("\(i % 10)", replacementRange: none)
            um.endUndoGrouping()
        }
        let t0 = nowMs()
        for _ in 0..<500 { um.undo() }
        let tUndo = nowMs() - t0
        let t1 = nowMs()
        for _ in 0..<500 { um.redo() }
        let tRedo = nowMs() - t1
        XCTAssertEqual(e.engine.snapshotString(), tv.string)
        csv.add("5.edit", "undo500_ms", tUndo, "ms", note: source)
        csv.add("5.edit", "redo500_ms", tRedo, "ms")
        let t2 = nowMs()
        let found = try e.findAll(pattern: "\\bconst\\s+(\\w+)")
        csv.add("5.edit", "regex_find_20k_ms", nowMs() - t2, "ms", note: "\(found.count) matches")
        let t3 = nowMs()
        let n = try e.replaceAll(pattern: "\\bconst\\s+(\\w+)", template: "let $1")
        let tRep = nowMs() - t3
        XCTAssertEqual(n, found.count)
        XCTAssertEqual(e.engine.snapshotString(), tv.string)
        csv.add("5.edit", "regex_replace_20k_ms", tRep, "ms", note: "\(n) replaced, 1 undo group")
        let t4 = nowMs()
        um.undo()
        csv.add("5.edit", "undo_replace_ms", nowMs() - t4, "ms")
        XCTAssertEqual(e.engine.snapshotString(), tv.string)
        var cursors: [NSRange] = []
        for l in stride(from: 100, to: 600, by: 10) { cursors.append(NSRange(location: e.engine.lineStart(l), length: 0)) }
        e.cursors.set(cursors)
        let t5 = nowMs()
        e.typeAtCursors("// ")
        csv.add("5.edit", "multicursor_\(cursors.count)_type_ms", nowMs() - t5, "ms")
        XCTAssertEqual(e.engine.snapshotString(), tv.string)
        w.close()
    }

    func testS6GutterAfterTypingAndScroll() {
        let (text, _) = Corpus.tsText(lines: 20_000)
        let (e, w) = Harness.makeEditor(text: text)
        Harness.settle(e, w)
        e.scrollTo(line: 12_345)
        Harness.settle(e, w)
        e.toggleBookmark(line: 12_350)
        e.setDiffMark(line: 12_352, .added)
        var draws: [Double] = []
        for _ in 0..<50 {
            e.scrollView.verticalRulerView?.needsDisplay = true
            let t0 = nowMs()
            e.scrollView.verticalRulerView?.displayIfNeeded()
            draws.append(nowMs() - t0)
        }
        csv.add("6.gutter", "draw_p50", Harness.percentile(draws, 0.5), "ms", note: "lines drawn \(e.lastGutterLines)")
        csv.add("6.gutter", "draw_p95", Harness.percentile(draws, 0.95), "ms")
        XCTAssertGreaterThan(e.lastGutterLines, 20)
        e.textView.setSelectedRange(NSRange(location: e.engine.lineStart(12_340), length: 0))
        e.textView.insertText("a\nb\nc\n", replacementRange: none)
        XCTAssertTrue(e.markers.bookmarks.contains(12_353))
        XCTAssertEqual(e.markers.diff[12_352 + 3], .added)
        w.close()
    }

    func testS7RamTenFiles() {
        var texts: [String] = []
        for i in 0..<10 { texts.append(Corpus.tsText(lines: 5_000, seed: i * 7).text) }
        for _ in 0..<2 { Harness.pump(0.1) }
        let textBytes = texts.reduce(0) { $0 + $1.utf8.count }
        malloc_zone_pressure_relief(nil, 0)
        let base = Harness.footprintMB()
        var allOpen = 0.0
        weak var probe: EditorView?
        autoreleasepool {
            var editors: [(EditorView, NSWindow)] = []
            for t in texts {
                let (e, w) = Harness.makeEditor(text: t)
                e.startBackgroundStatePass()
                Harness.settle(e, w)
                e.highlightVisible(sync: true)
                editors.append((e, w))
            }
            Harness.pump(0.5)
            allOpen = Harness.footprintMB()
            probe = editors[0].0
            for (_, w) in editors { w.close() }
            editors.removeAll()
        }
        Harness.pump(0.5)
        malloc_zone_pressure_relief(nil, 0)
        let after = Harness.footprintMB()
        csv.add("7.ram", "baseline_footprint", base, "MB", note: "10 files x 5000 lines = \(textBytes / 1024) KB source")
        csv.add("7.ram", "A_10_editors_10_windows_delta", allOpen - base, "MB", note: "worst case, each editor has its own 1000x700 window")
        csv.add("7.ram", "A_per_editor", (allOpen - base) / 10, "MB")
        csv.add("7.ram", "A_after_release_delta", after - base, "MB", note: "EditorView deallocated: \(probe == nil)")

        let (host, win) = Harness.makeEditor(text: "")
        Harness.pump(0.2)
        malloc_zone_pressure_relief(nil, 0)
        let base2 = Harness.footprintMB()
        var pool: [EditorView] = []
        for t in texts {
            let e = EditorView(frame: NSRect(x: 0, y: 0, width: 1000, height: 700))
            win.contentView = e.scrollView
            e.load(text: t)
            e.startBackgroundStatePass()
            Harness.settle(e, win)
            e.highlightVisible(sync: true)
            pool.append(e)
        }
        Harness.pump(0.5)
        let tabs = Harness.footprintMB()
        let one = EditorView(frame: NSRect(x: 0, y: 0, width: 1000, height: 700))
        _ = host
        win.contentView = one.scrollView
        pool.removeAll()
        Harness.pump(0.5)
        malloc_zone_pressure_relief(nil, 0)
        let tabsAfter = Harness.footprintMB()
        csv.add("7.ram", "B_10_editors_1_window_delta", tabs - base2, "MB", note: "tab model, 10 EditorView loaded, only last attached, all viewport-laid-out once")
        csv.add("7.ram", "B_per_editor", (tabs - base2) / 10, "MB")
        csv.add("7.ram", "B_after_release_delta", tabsAfter - base2, "MB")
        win.close()
    }
}
