import XCTest
@testable import E2EBridge

@MainActor
struct FakeAX: E2EAXNode {
    var axIdentifier = ""
    var axRole = "AXGroup"
    var axSubrole = ""
    var axLabel = ""
    var axValue = ""
    var axFrame = CGRect(x: 100, y: 100, width: 50, height: 20)
    var axEnabled = true
    var axFocused = false
    var axChildren: [any E2EAXNode] = []
}

@MainActor
final class BuilderTests: XCTestCase {
    let map = E2EFrameMap(windowFrame: CGRect(x: 100, y: 100, width: 400, height: 300))

    func testFrameMapFlipsToTopLeft() {
        let b = map.bounds(of: CGRect(x: 110, y: 370, width: 50, height: 20))
        XCTAssertEqual(b, E2EBounds(x: 10, y: 10, w: 50, h: 20))
        let p = map.screenPoint(x: 10, y: 10)
        XCTAssertEqual(p, CGPoint(x: 110, y: 390))
    }

    func testTransparentGroupsAreHoistedAndIdsKept() {
        let btn = FakeAX(axIdentifier: "kit.button.save", axRole: "AXButton", axLabel: "Save", axFrame: CGRect(x: 110, y: 370, width: 50, height: 20))
        let plain = FakeAX(axRole: "AXButton", axFrame: CGRect(x: 120, y: 340, width: 30, height: 20))
        let label = FakeAX(axRole: "AXStaticText", axLabel: "Hello", axFrame: CGRect(x: 120, y: 300, width: 30, height: 20))
        let blank = FakeAX(axRole: "AXStaticText", axFrame: CGRect(x: 120, y: 280, width: 30, height: 20))
        let group = FakeAX(axRole: "AXGroup", axChildren: [btn, plain, label, blank])
        let out = E2ENodeBuilder.build(group, map: map)
        XCTAssertEqual(out.map(\.id), ["kit.button.save", "", ""])
        XCTAssertEqual(out[0].role, "button")
        XCTAssertEqual(out[0].label, "Save")
        XCTAssertEqual(out[2].role, "text")
        XCTAssertTrue(out.allSatisfy(\.visible))
    }

    func testInfiniteFrameStillEncodes() {
        let odd = FakeAX(axIdentifier: "a", axRole: "AXButton", axFrame: .null)
        let out = E2ENodeBuilder.build(FakeAX(axChildren: [odd]), map: map)
        XCTAssertEqual(out[0].bounds, E2EBounds(x: 0, y: 0, w: 0, h: 0))
        XCTAssertFalse(out[0].visible)
        XCTAssertNotEqual(out[0].json, .null)
    }

    func testOffscreenAndZeroSizeAreNotVisible() {
        let off = FakeAX(axIdentifier: "a", axRole: "AXButton", axFrame: CGRect(x: 900, y: 100, width: 10, height: 10))
        let zero = FakeAX(axIdentifier: "b", axRole: "AXButton", axFrame: CGRect(x: 120, y: 120, width: 0, height: 0))
        let out = E2ENodeBuilder.build(FakeAX(axChildren: [off, zero]), map: map)
        XCTAssertEqual(out.map(\.visible), [false, false])
    }

    func testNestedChildrenKeepStructure() {
        let inner = FakeAX(axIdentifier: "kit.input.name.field", axRole: "AXTextField", axValue: "abc")
        let outer = FakeAX(axIdentifier: "kit.input.name", axRole: "AXGroup", axChildren: [inner])
        let out = E2ENodeBuilder.build(outer, map: map)
        XCTAssertEqual(out.count, 1)
        XCTAssertEqual(out[0].role, "textfield")
        XCTAssertEqual(out[0].children.first?.value, "abc")
        XCTAssertEqual(out[0].children.first?.role, "textfield")
    }

    func testBudgetStopsHugeTrees() {
        var node = FakeAX(axIdentifier: "leaf", axRole: "AXButton")
        for i in 0..<(E2ENodeBuilder.maxDepth + 10) { node = FakeAX(axIdentifier: "n\(i)", axRole: "AXButton", axChildren: [node]) }
        let out = E2ENodeBuilder.build(node, map: map)
        XCTAssertEqual(out.first?.flat.count, E2ENodeBuilder.maxDepth)
    }
}
