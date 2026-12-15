import XCTest
import OrreryBridge
@testable import Router

final class HeaderChipsTests: XCTestCase {
    func testNoHeaderNoChips() {
        XCTAssertTrue(HeaderChips.counts(nil).isEmpty)
        XCTAssertNil(HeaderChips.worst(nil))
    }

    func testCountsSkipZerosAndKeepStatus() {
        var h = CoreHeader()
        h.needs = 2
        h.idle = 4
        let chips = HeaderChips.counts(h)
        XCTAssertEqual(chips.map(\.key), ["status.hdr.needs", "status.hdr.idle"])
        XCTAssertEqual(chips.map(\.status), [.waiting, .idle])
        XCTAssertEqual(chips.map(\.count), [2, 4])
    }

    func testWorstLevelMapsToStatus() {
        var h = CoreHeader()
        h.worstProvider = "codex"
        h.worstLeft = 7
        h.worstLevel = "critical"
        XCTAssertEqual(HeaderChips.worst(h), HeaderWorst(provider: .codex, left: 7, status: .error, stale: false))
        h.worstLevel = "warn"
        h.worstStale = true
        XCTAssertEqual(HeaderChips.worst(h)?.status, .waiting)
        XCTAssertEqual(HeaderChips.worst(h)?.stale, true)
        h.worstLevel = "ok"
        XCTAssertEqual(HeaderChips.worst(h)?.status, .done)
    }
}
