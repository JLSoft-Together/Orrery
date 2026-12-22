import XCTest
import OrreryBridge
@testable import Router

final class AccountUseTests: XCTestCase {
    func testKeepsTheAccountFromLaunchUntilThePaneCloses() {
        var use = AccountUse()
        let a = AccountUse.Pane(tab: "1", provider: "claude"), b = AccountUse.Pane(tab: "2", provider: "claude")
        use.note(live: [a], picks: ["claude": "c1"])
        use.note(live: [a, b], picks: ["claude": "c2"])
        XCTAssertEqual(use.ids("claude", live: [a, b]), ["c1", "c2"])
        XCTAssertEqual(use.ids("claude", live: [b]), ["c2"])
        XCTAssertEqual(use.ids("codex", live: [a, b]), [])
        use.note(live: [], picks: [:])
        XCTAssertEqual(use.ids("claude", live: [a, b]), [])
    }

    func testAnAutoPaneBlocksEveryAccountOfItsProvider() {
        XCTAssertEqual(AccountUse.blocked(["auto"], all: ["b", "a"]), ["a", "auto", "b"])
        XCTAssertEqual(AccountUse.blocked(["a"], all: ["b", "a"]), ["a"])
    }
}
