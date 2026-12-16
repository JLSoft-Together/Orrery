import XCTest
@testable import E2EBridge
import OrreryBridge

final class QueryTests: XCTestCase {
    func testGlob() {
        XCTAssertTrue(E2EQuery.glob("kit.button.*", "kit.button.save"))
        XCTAssertTrue(E2EQuery.glob("*.save", "kit.button.save"))
        XCTAssertTrue(E2EQuery.glob("kit.*.save", "kit.button.save"))
        XCTAssertFalse(E2EQuery.glob("kit.button.*", "kit.chip.save"))
        XCTAssertTrue(E2EQuery.glob("kit.button.save", "kit.button.save"))
        XCTAssertFalse(E2EQuery.glob("kit.button.save", "kit.button.save2"))
    }

    func testFindFiltersAndAmbiguity() throws {
        let root = sampleRoot()
        let rows = try E2EQuery.matches(root, .init(id: "rail.row.*", all: true))
        XCTAssertEqual(rows.map(\.id), ["rail.row.s-1", "rail.row.s-2"])
        XCTAssertThrowsError(try E2EQuery.pickOne(rows, what: "rail.row.*")) { XCTAssertEqual(($0 as? E2EFailure)?.code, .ambiguous) }
        XCTAssertThrowsError(try E2EQuery.pickOne([], what: "x")) { XCTAssertEqual(($0 as? E2EFailure)?.code, .notFound) }
        let byText = try E2EQuery.matches(root, .init(text: "beta"))
        XCTAssertEqual(try E2EQuery.pickOne(byText, what: "beta").id, "rail.row.s-2")
        let byRole = try E2EQuery.matches(root, .init(role: "image"))
        XCTAssertEqual(byRole.map(\.id), ["kit.button.save.icon"])
    }

    func testWithinLimitsToDescendants() throws {
        let hits = try E2EQuery.matches(sampleRoot(), .init(within: "kit.button.save", all: true))
        XCTAssertEqual(hits.map(\.id), ["kit.button.save.icon"])
        XCTAssertThrowsError(try E2EQuery.matches(sampleRoot(), .init(within: "nope", all: true)))
    }

    func testTreePruneAndRoot() throws {
        let root = sampleRoot()
        XCTAssertEqual(try E2EQuery.tree(root, from: nil, depth: 0, visibleOnly: false).children.count, 0)
        XCTAssertEqual(try E2EQuery.tree(root, from: nil, depth: nil, visibleOnly: true).children.count, 4)
        XCTAssertEqual(try E2EQuery.tree(root, from: "kit.button.save", depth: nil, visibleOnly: false).children.first?.id, "kit.button.save.icon")
        XCTAssertThrowsError(try E2EQuery.tree(root, from: "zz", depth: nil, visibleOnly: false))
    }

    func testNodeConditions() throws {
        let root = sampleRoot()
        let c: (String) -> JSONValue = { E2EJSON.parse($0)! }
        XCTAssertTrue(try E2EQuery.nodeMet(c(#"{"id":"rail.row.*","count":2}"#), root))
        XCTAssertTrue(try E2EQuery.nodeMet(c(#"{"id":"kit.chip.hidden","hidden":true}"#), root))
        XCTAssertFalse(try E2EQuery.nodeMet(c(#"{"id":"missing","visible":true}"#), root))
        XCTAssertTrue(try E2EQuery.nodeMet(c(#"{"id":"kit.button.off","enabled":false}"#), root))
        XCTAssertTrue(try E2EQuery.nodeMet(c(#"{"id":"kit.button.save","text":"Sav"}"#), root))
        XCTAssertThrowsError(try E2EQuery.nodeMet(c(#"{"visible":true}"#), root))
    }

    func testSignatureChangesWithContent() {
        var root = sampleRoot()
        let a = E2EQuery.signature(root)
        XCTAssertEqual(a, E2EQuery.signature(root))
        root.children[0].label = "changed"
        XCTAssertNotEqual(a, E2EQuery.signature(root))
    }

    func testRoleMapping() {
        XCTAssertEqual(E2ERole.map(axRole: "AXButton", subrole: "", id: ""), "button")
        XCTAssertEqual(E2ERole.map(axRole: "AXCheckBox", subrole: "AXSwitch", id: ""), "switch")
        XCTAssertEqual(E2ERole.map(axRole: "AXGroup", subrole: "", id: ""), nil)
        XCTAssertEqual(E2ERole.map(axRole: "AXGroup", subrole: "", id: "kit.chip.new"), "button")
        XCTAssertEqual(E2ERole.map(axRole: "AXGroup", subrole: "", id: "rail.list"), "text")
        XCTAssertEqual(E2ERole.map(axRole: "AXImage", subrole: "", id: "kit.chart.usage"), "chart")
        XCTAssertEqual(E2ERole.map(axRole: "AXGroup", subrole: "", id: "kit.terminal.pane"), "terminal")
        XCTAssertEqual(E2ERole.kind(of: "kit.button.save.icon"), "button")
        XCTAssertNil(E2ERole.kind(of: "rail.row.s-1"))
        for r in Array(E2ERole.byAX.values) + Array(E2ERole.byKind.values) { XCTAssertTrue(E2ERole.closed.contains(r), r) }
    }
}
