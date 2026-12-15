import XCTest
import OrreryBridge
@testable import FeatureAgentTools

@MainActor
final class QueueTests: XCTestCase {
    func defaults() -> UserDefaults {
        let name = "queue-tests-\(UUID().uuidString)"
        let d = UserDefaults(suiteName: name)!
        d.removePersistentDomain(forName: name)
        return d
    }

    func testLimits() {
        var q = PaneQueue()
        XCTAssertFalse(q.add("   "))
        for i in 0..<PaneQueue.maxItems { XCTAssertTrue(q.add("i\(i)")) }
        XCTAssertFalse(q.add("overflow"))
        var long = PaneQueue()
        long.add(String(repeating: "a", count: 25_000))
        XCTAssertEqual(long.items[0].text.count, PaneQueue.maxText)
    }

    func testMoveRemoveTake() {
        var q = PaneQueue()
        for (i, t) in ["a", "b", "c"].enumerated() { q.add(t, id: "\(i)") }
        q.move("2", by: -1)
        XCTAssertEqual(q.items.map(\.text), ["a", "c", "b"])
        q.move("0", by: -1)
        XCTAssertEqual(q.items.map(\.text), ["a", "c", "b"])
        q.remove("1")
        XCTAssertEqual(q.takeNext()?.text, "a")
        XCTAssertEqual(q.items.map(\.text), ["c"])
    }

    func testAutoFillRule() {
        XCTAssertTrue(QueueAutoFill.shouldFill(previous: .working, next: .idle, paused: false, hasItems: true))
        XCTAssertFalse(QueueAutoFill.shouldFill(previous: .working, next: .idle, paused: true, hasItems: true))
        XCTAssertFalse(QueueAutoFill.shouldFill(previous: .working, next: .idle, paused: false, hasItems: false))
        XCTAssertFalse(QueueAutoFill.shouldFill(previous: .idle, next: .idle, paused: false, hasItems: true))
        XCTAssertFalse(QueueAutoFill.shouldFill(previous: nil, next: .idle, paused: false, hasItems: true))
        XCTAssertFalse(QueueAutoFill.shouldFill(previous: .working, next: .waiting, paused: false, hasItems: true))
    }

    func testStorePersistsAndFills() {
        let d = defaults()
        let s = PromptQueueStore(defaults: d)
        XCTAssertTrue(s.add("pane1", text: "one"))
        XCTAssertTrue(s.add("pane1", text: "two"))
        XCTAssertEqual(PromptQueueStore(defaults: d).queue("pane1").items.map(\.text), ["one", "two"])
        var filled: [String] = []
        XCTAssertTrue(s.sessionChanged("pane1", previous: .working, next: .idle) { filled.append($0) })
        XCTAssertEqual(filled, ["one"])
        s.setPaused("pane1", true)
        XCTAssertFalse(s.sessionChanged("pane1", previous: .working, next: .idle) { filled.append($0) })
        XCTAssertTrue(s.fillNow("pane1") { filled.append($0) })
        XCTAssertEqual(filled, ["one", "two"])
        XCTAssertFalse(s.fillNow("pane1") { filled.append($0) })
        XCTAssertTrue(PromptQueueStore(defaults: d).queue("pane1").paused)
    }

    func testPruneAndEmptyCleanup() {
        let s = PromptQueueStore(defaults: defaults())
        s.add("a", text: "x")
        s.add("b", text: "y")
        s.prune(liveKeys: ["a"])
        XCTAssertEqual(Set(s.queues.keys), ["a"])
        s.remove("a", id: s.queue("a").items[0].id)
        XCTAssertTrue(s.queues.isEmpty)
    }
}
