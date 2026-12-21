import XCTest
import CoreGraphics
@testable import FeatureWorkspace

@MainActor
final class TabSpringTests: XCTestCase {
    private let frames: [String: TabSpringFrame] = [
        "a1": TabSpringFrame(group: "g1", rect: CGRect(x: 0, y: 0, width: 100, height: 26)),
        "a2": TabSpringFrame(group: "g1", rect: CGRect(x: 106, y: 0, width: 100, height: 26)),
        "b1": TabSpringFrame(group: "g2", rect: CGRect(x: 300, y: 0, width: 100, height: 26)),
    ]

    func testTargetHitsTabUnderPointer() {
        XCTAssertEqual(TabSpring.target(at: CGPoint(x: 350, y: 10), frames: frames, excluding: "g1"), "b1")
        XCTAssertNil(TabSpring.target(at: CGPoint(x: 250, y: 10), frames: frames, excluding: "g1"))
        XCTAssertNil(TabSpring.target(at: CGPoint(x: 350, y: 40), frames: frames, excluding: "g1"))
    }

    func testTargetSkipsSourceGroup() {
        XCTAssertNil(TabSpring.target(at: CGPoint(x: 50, y: 10), frames: frames, excluding: "g1"))
        XCTAssertEqual(TabSpring.target(at: CGPoint(x: 50, y: 10), frames: frames, excluding: nil), "a1")
    }

    func testHoldIs600Ms() {
        XCTAssertEqual(TabSpring.holdMs, 600)
    }

    func testTrackerFiresOncePerHover() {
        var t = TabSpringTracker()
        XCTAssertNil(t.fire())
        XCTAssertTrue(t.move(to: "b1"))
        XCTAssertFalse(t.move(to: "b1"))
        XCTAssertEqual(t.fire(), "b1")
        XCTAssertNil(t.fire())
        XCTAssertTrue(t.move(to: nil))
        XCTAssertTrue(t.move(to: "b1"))
        XCTAssertEqual(t.fire(), "b1")
    }

    func testFrameBookSetAndRemoveOnlyOwnGroup() {
        let book = TabFrameBook()
        let r = CGRect(x: 1, y: 2, width: 3, height: 4)
        book.set("t", group: "g1", rect: r)
        XCTAssertEqual(book.frames["t"]?.rect, r)
        book.set("t", group: "g2", rect: nil)
        XCTAssertNotNil(book.frames["t"])
        book.set("t", group: "g1", rect: nil)
        XCTAssertNil(book.frames["t"])
    }

    private func wait(_ timeout: Double = 3, until done: () -> Bool) async {
        let end = ContinuousClock.now + .seconds(timeout)
        while !done(), ContinuousClock.now < end { try? await Task.sleep(for: .milliseconds(10)) }
    }

    func testDriverActivatesAfterHold() async {
        let d = TabSpringDriver()
        d.hold = .milliseconds(20)
        var opened: [String] = []
        d.onSpring = { opened.append($0) }
        d.hover("b1")
        XCTAssertEqual(d.hovered, "b1")
        await wait { !opened.isEmpty }
        XCTAssertEqual(opened, ["b1"])
        try? await Task.sleep(for: .milliseconds(150))
        XCTAssertEqual(opened, ["b1"])
    }

    func testDriverDoesNotActivateWhenPointerLeavesOrChanges() async {
        let d = TabSpringDriver()
        d.hold = .milliseconds(250)
        var opened: [String] = []
        d.onSpring = { opened.append($0) }
        d.hover("b1")
        d.hover(nil)
        try? await Task.sleep(for: .milliseconds(500))
        XCTAssertTrue(opened.isEmpty)
        d.hover("b1")
        d.hover("c1")
        await wait(5) { !opened.isEmpty }
        XCTAssertEqual(opened, ["c1"])
    }

    func testCancelClearsHover() async {
        let d = TabSpringDriver()
        d.hold = .milliseconds(20)
        var opened: [String] = []
        d.onSpring = { opened.append($0) }
        d.hover("b1")
        d.cancel()
        XCTAssertNil(d.hovered)
        try? await Task.sleep(for: .milliseconds(300))
        XCTAssertTrue(opened.isEmpty)
    }
}
