import XCTest
import FeatureNotify
@testable import AppShell

final class NoticeLinkRouteTests: XCTestCase {
    func testMenuAndSnoozeGoToCore() {
        XCTAssertEqual(NoticeLinkRoute.decide("agent-monitor://menu?k=a&p=b&s=c&i=1"), .core)
        XCTAssertEqual(NoticeLinkRoute.decide("agent-monitor://snooze?k=a"), .core)
        XCTAssertEqual(NoticeLinkRoute.decide("agent-monitor://focus?k=a"), .core)
    }

    func testAFocusLinkWithASessionOpensThatSession() {
        XCTAssertEqual(NoticeLinkRoute.decide("agent-monitor://focus?k=a&t=s%2F1"), .alert(.session("s/1")))
        XCTAssertEqual(NoticeLinkRoute.decide("agent-monitor://focus?k=a&t="), .core)
        XCTAssertEqual(NoticeLinkRoute.decide("agent-monitor://focus?t=s1"), .reveal)
    }

    func testADiskAlertOpensTheDiskPageAndATestOnlyOpensTheApp() {
        XCTAssertEqual(NoticeLinkRoute.decide("agent-monitor://focus?k=a&page=disk"), .alert(.disk))
        XCTAssertEqual(NoticeLinkRoute.decide("agent-monitor://focus?k=a&page=other"), .core)
        XCTAssertEqual(NoticeLinkRoute.decide("agent-monitor://focus?k=a&test=1"), .core)
    }

    func testAlertLinksKeepTheirTarget() {
        for link in [AlertLink.tab("tab:1"), .session("s/1"), .usage, .disk] {
            XCTAssertEqual(AlertLink(link.text), link)
            XCTAssertEqual(NoticeLinkRoute.decide(link.text), .alert(link))
        }
        XCTAssertNil(AlertLink("orrery-alert:tab:"))
        XCTAssertNil(AlertLink("agent-monitor://usage"))
    }

    func testWebAndEmpty() {
        XCTAssertEqual(NoticeLinkRoute.decide("https://example.com/x"), .web(URL(string: "https://example.com/x")!))
        XCTAssertEqual(NoticeLinkRoute.decide(""), .reveal)
        XCTAssertEqual(NoticeLinkRoute.decide("file:///etc/passwd"), .reveal)
    }
}
