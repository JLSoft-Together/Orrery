import XCTest
@testable import AppShell

final class NoticeLinkRouteTests: XCTestCase {
    func testMenuAndSnoozeGoToCore() {
        XCTAssertEqual(NoticeLinkRoute.decide("agent-monitor://menu?k=a&p=b&s=c&i=1"), .core)
        XCTAssertEqual(NoticeLinkRoute.decide("agent-monitor://snooze?k=a"), .core)
        XCTAssertEqual(NoticeLinkRoute.decide("agent-monitor://focus?k=a"), .core)
    }

    func testWebAndEmpty() {
        XCTAssertEqual(NoticeLinkRoute.decide("https://example.com/x"), .web(URL(string: "https://example.com/x")!))
        XCTAssertEqual(NoticeLinkRoute.decide(""), .reveal)
        XCTAssertEqual(NoticeLinkRoute.decide("file:///etc/passwd"), .reveal)
    }
}
