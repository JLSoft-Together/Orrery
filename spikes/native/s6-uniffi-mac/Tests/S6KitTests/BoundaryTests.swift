@preconcurrency import OrreryFFI
import S6Kit
import XCTest

@MainActor
final class BoundaryTests: XCTestCase {
    func testRawPanicSurfacesAsInternalError() {
        XCTAssertThrowsError(try panicRaw(msg: "raw boom")) { error in
            XCTAssertFalse(error is SpikeError, "\(error)")
            XCTAssertTrue("\(error)".contains("raw boom"), "\(error)")
        }
        XCTAssertEqual(try panicRaw(msg: ""), 0)
    }

    func testGuardedPanicMapsToTypedError() {
        XCTAssertThrowsError(try panicGuarded(msg: "guarded boom")) { error in
            guard case SpikeError.Internal(let m) = error else { return XCTFail("\(error)") }
            XCTAssertTrue(m.contains("guarded boom"))
        }
    }

    func testAsyncPanicSurfacesAsError() async {
        do {
            _ = try await panicAsync(msg: "async boom")
            XCTFail("no error")
        } catch {
            XCTAssertTrue("\(error)".contains("async boom"), "\(error)")
        }
        let ok = try? await panicAsync(msg: "")
        XCTAssertEqual(ok, 2)
    }

    func testLiftApplyHundredRowsUnderOneMs() {
        let r = Micro.liftApply(rows: 100, iters: 300)
        print(r.summary)
        XCTAssertLessThan(r.liftApply.p95, 1.0)
        XCTAssertGreaterThan(r.bytes, 10_000)
    }

    func testTokenCancelEndsFutureFast() async {
        let r = await Micro.cancelToken()
        print(r.summary)
        XCTAssertTrue(r.threw)
        XCTAssertLessThan(r.cancelToEndMs, 50)
    }

    func testPlainCancelIsMeasured() async {
        let r = await Micro.cancelPlain(sleepMs: 600, cancelAfterMs: 50)
        print(r.summary)
        XCTAssertGreaterThan(r.cancelToEndMs, 0)
    }
}
