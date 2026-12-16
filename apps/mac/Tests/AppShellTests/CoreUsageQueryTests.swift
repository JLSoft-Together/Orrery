import XCTest
import FeatureUsage
@testable import Router

final class CoreUsageQueryTests: XCTestCase {
    func testFullQueryCarriesMetricSeriesAndFilters() {
        var cal = Calendar(identifier: .gregorian)
        cal.timeZone = TimeZone(identifier: "UTC")!
        let now = Date(timeIntervalSince1970: 1_797_000_000)
        var q = UsageQuery(period: .month)
        q.metric = .cost
        q.project = "/w/app"
        q.selectedDay = "2026-12-12"
        let json = CoreContexts.json(CoreContexts.usage(q, now: now, calendar: cal))
        XCTAssertTrue(json.contains(#""range":"30d""#))
        XCTAssertTrue(json.contains(#""metric":"cost""#))
        XCTAssertTrue(json.contains(#""hidden":["cacheRead"]"#))
        XCTAssertTrue(json.contains(#""project":"\/w\/app""#))
        XCTAssertTrue(json.contains(#""selectedDay":"2026-12-12""#))
        XCTAssertFalse(json.contains("model"))
    }
}
