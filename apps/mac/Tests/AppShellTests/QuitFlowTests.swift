import XCTest
import OrreryBridge
@testable import AppShell

@MainActor
final class QuitFlowTests: XCTestCase {
    private var asked: [@MainActor @Sendable (Bool) -> Void] = []
    private var settled: [Bool] = []
    private var fallbacks = 0
    private var flushOk = true
    private var accept = true
    private var fallbackAnswer = false
    private var marks: [String: UInt64] = [:]

    private func flow(maxTicks: Int = 1000) -> QuitFlow {
        QuitFlow(ports: QuitFlow.Ports(
            flush: { [unowned self] in flushOk },
            ask: { [unowned self] done in
                if accept { asked.append(done) }
                return accept
            },
            marks: { [unowned self] in marks },
            fallback: { [unowned self] in
                fallbacks += 1
                return fallbackAnswer
            },
            settle: { [unowned self] in settled.append($0) }
        ), tick: .milliseconds(5), maxTicks: maxTicks)
    }

    private func until(_ what: String, line: UInt = #line, _ ok: () -> Bool) async {
        for _ in 0..<400 {
            if ok() { return }
            try? await Task.sleep(for: .milliseconds(5))
        }
        XCTFail("timeout: \(what)", line: line)
    }

    func testCoreSaysYes() async {
        marks = ["a": 3]
        let f = flow()
        XCTAssertTrue(f.begin())
        XCTAssertFalse(f.begin())
        await until("asked") { self.asked.count == 1 }
        XCTAssertEqual(settled, [])
        asked[0](true)
        XCTAssertEqual(settled, [true])
        XCTAssertEqual(fallbacks, 0)
    }

    func testCancelOrAFailedSaveStaysAndCanBeAskedAgain() async {
        let f = flow()
        XCTAssertTrue(f.begin())
        await until("asked") { self.asked.count == 1 }
        asked[0](false)
        XCTAssertEqual(settled, [false])
        XCTAssertTrue(f.begin())
        await until("asked again") { self.asked.count == 2 }
        asked[1](true)
        XCTAssertEqual(settled, [false, true])
    }

    func testTextTypedAfterTheQuestionIsAskedAboutAgain() async {
        marks = ["a": 3]
        let f = flow()
        _ = f.begin()
        await until("asked") { self.asked.count == 1 }
        marks = ["a": 4]
        asked[0](true)
        XCTAssertEqual(settled, [])
        await until("asked again") { self.asked.count == 2 }
        marks = [:]
        asked[1](true)
        XCTAssertEqual(settled, [true])
    }

    func testASilentCoreStaysUnlessTheOwnerSaysSoAndLateAnswersAreDropped() async {
        let f = flow(maxTicks: 4)
        _ = f.begin()
        await until("timeout") { self.settled.count == 1 }
        XCTAssertEqual(settled, [false])
        XCTAssertEqual(fallbacks, 1)
        asked[0](true)
        XCTAssertEqual(settled, [false])
        fallbackAnswer = true
        _ = f.begin()
        await until("second") { self.settled.count == 2 }
        XCTAssertEqual(settled, [false, true])
    }

    func testABusyCoreMeansStay() async {
        accept = false
        let f = flow()
        _ = f.begin()
        await until("settled") { self.settled.count == 1 }
        XCTAssertEqual(settled, [false])
        XCTAssertEqual(fallbacks, 0)
    }

    func testUnreportedEditsNeverQuitSilently() async {
        flushOk = false
        let f = flow()
        _ = f.begin()
        await until("settled") { self.settled.count == 1 }
        XCTAssertEqual(settled, [false])
        XCTAssertEqual(fallbacks, 1)
        XCTAssertEqual(asked.count, 0)
    }

    func testAnApprovalFromElsewhereEndsTheQuestion() async {
        let f = flow()
        f.approve()
        XCTAssertEqual(settled, [])
        _ = f.begin()
        await until("asked") { self.asked.count == 1 }
        f.approve()
        asked[0](false)
        XCTAssertEqual(settled, [true])
    }

    func testFallbackTextNamesWhatIsLost() {
        let text = QuitGuard.unanswered(running: 2, unsaved: 3)
        XCTAssertEqual(text.split(separator: "\n").count, 3)
        XCTAssertTrue(text.contains("2") && text.contains("3"))
        XCTAssertEqual(QuitGuard.unanswered(running: 0, unsaved: 0).split(separator: "\n").count, 1)
    }
}
