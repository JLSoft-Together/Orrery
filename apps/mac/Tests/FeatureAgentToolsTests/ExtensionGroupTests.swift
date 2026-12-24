import XCTest
@testable import FeatureAgentTools

final class ExtensionGroupTests: XCTestCase {
    func testGroupsKeepOrderAndCountWhatIsOn() {
        func item(_ kind: String, _ name: String, _ on: Bool) -> ProjectExtension {
            ProjectExtension(kind: kind, name: name, scope: "user", enabled: on, locked: false)
        }
        let groups = ExtensionGroup.of([item("plugin", "p", true), item("mcp", "a", true), item("mcp", "b", false)])
        XCTAssertEqual(groups.map(\.kind), ["mcp", "plugin"])
        XCTAssertEqual(groups[0].items.map(\.name), ["a", "b"])
        XCTAssertEqual(groups[0].onCount(\.enabled), 1)
        XCTAssertEqual(ExtensionGroup.of([]), [])
    }
}
