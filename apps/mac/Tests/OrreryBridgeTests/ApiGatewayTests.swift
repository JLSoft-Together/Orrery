import XCTest
@testable import OrreryBridge

final class SlowChannels: Channels, @unchecked Sendable {
    private let lock = NSLock()
    private var count: [String: Int] = [:]
    private var gate: [CheckedContinuation<Void, Never>] = []
    private var open = false
    var replies: [String: Result<JSONValue, ChannelError>] = [:]
    let hold: Bool

    init(hold: Bool = false) { self.hold = hold }

    func calls(_ c: String) -> Int { lock.withLock { count[c, default: 0] } }

    func release() {
        let waiting: [CheckedContinuation<Void, Never>] = lock.withLock {
            open = true
            defer { gate = [] }
            return gate
        }
        waiting.forEach { $0.resume() }
    }

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        lock.withLock { count[channel, default: 0] += 1 }
        if hold {
            await withCheckedContinuation { (c: CheckedContinuation<Void, Never>) in
                let resume = lock.withLock { () -> Bool in
                    if open { return true }
                    gate.append(c)
                    return false
                }
                if resume { c.resume() }
            }
        }
        return lock.withLock { replies[channel] } ?? .success(.string(channel))
    }
}

final class ApiGatewayTests: XCTestCase {
    func testEveryP3AndP4ChannelRoundTrips() async throws {
        let fake = SlowChannels()
        let api = ApiGateway(transport: fake)
        XCTAssertEqual(ApiCatalog.p3.count, 28)
        XCTAssertEqual(ApiCatalog.p4.count, 9)
        for ch in ApiCatalog.p3 + ApiCatalog.p4 {
            let out = try await api.call(ch.name, [.string("x")])
            XCTAssertEqual(out, .string(ch.name))
            XCTAssertEqual(fake.calls(ch.name), 1)
        }
    }

    func testCatalogHasNoDuplicatesAcrossDomains() {
        let names = (ApiCatalog.p3 + ApiCatalog.p4).map(\.name)
        XCTAssertEqual(Set(names).count, names.count)
    }

    func testUnknownChannelIsInvalidInDomainAndNotFoundInGateway() async {
        let api = ApiGateway(transport: SlowChannels())
        do { _ = try await api.layouts.call("ccm:cmdhist-list"); XCTFail() } catch { XCTAssertEqual(error, .invalid) }
        do { _ = try await api.call("ccm:nope"); XCTFail() } catch { XCTAssertEqual(error, .notFound) }
    }

    func testErrorMapping() {
        XCTAssertEqual(AppError(channel: .failed("denied")), .denied)
        XCTAssertEqual(AppError(channel: .failed("notFound: ccm:x")), .notFound)
        XCTAssertEqual(AppError(channel: .failed("busy")), .busy)
        XCTAssertEqual(AppError(channel: .failed("cancelled")), .cancelled)
        XCTAssertEqual(AppError(channel: .failed("invalid: layout")), .invalid)
        XCTAssertEqual(AppError(channel: .failed("failed: boom")), .failed("boom"))
        XCTAssertEqual(AppError(channel: .failed("unknown")), .unknown)
        XCTAssertEqual(AppError(channel: .failed("{\"code\":\"denied\",\"detail\":\"d\"}")), .denied)
        XCTAssertEqual(AppError(channel: .failed("{\"code\":\"failed\",\"detail\":\"d\"}")), .failed("d"))
        XCTAssertEqual(AppError(channel: .failed("weird text")), .failed("weird text"))
        XCTAssertEqual(AppError(channel: .notPorted("ccm:x")), .notFound)
        XCTAssertEqual(AppError(channel: .offline), .failed("offline"))
        XCTAssertEqual(AppError.wrap(CancellationError()), .cancelled)
    }

    func testErrorFromTransportSurfacesAsAppError() async {
        let fake = SlowChannels()
        fake.replies["ccm:layouts-save"] = .failure(.failed("denied"))
        let api = ApiGateway(transport: fake)
        do { _ = try await api.layouts.call("ccm:layouts-save"); XCTFail() } catch { XCTAssertEqual(error, .denied) }
    }

    func testDuplicateReadsShareOneCall() async throws {
        let fake = SlowChannels(hold: true)
        let api = ApiGateway(transport: fake)
        let a = Task { try await api.layouts.call("ccm:layouts-list", [.string("p")]) }
        let b = Task { try await api.layouts.call("ccm:layouts-list", [.string("p")]) }
        let other = Task { try await api.layouts.call("ccm:layouts-list", [.string("q")]) }
        while await api.layouts.inflightCount < 2 { await Task.yield() }
        fake.release()
        let (ra, rb, ro) = try await (a.value, b.value, other.value)
        XCTAssertEqual(ra, rb)
        XCTAssertEqual(ro, .string("ccm:layouts-list"))
        XCTAssertEqual(fake.calls("ccm:layouts-list"), 2)
        let inflight = await api.layouts.inflightCount
        XCTAssertEqual(inflight, 0)
    }

    func testWritesAreNeverCoalesced() async throws {
        let fake = SlowChannels(hold: true)
        let api = ApiGateway(transport: fake)
        let a = Task { try await api.cmdhist.call("ccm:cmdhist-add", [.string("ls")]) }
        let b = Task { try await api.cmdhist.call("ccm:cmdhist-add", [.string("ls")]) }
        while await api.cmdhist.inflightCount < 2 { await Task.yield() }
        fake.release()
        _ = try await (a.value, b.value)
        XCTAssertEqual(fake.calls("ccm:cmdhist-add"), 2)
    }

    func testCancelReturnsCancelledAndDropsFlight() async throws {
        let fake = SlowChannels(hold: true)
        let api = ApiGateway(transport: fake)
        let t = Task { try await api.prompts.call("ccm:prompts-get") }
        while await api.prompts.inflightCount < 1 { await Task.yield() }
        t.cancel()
        do { _ = try await t.value; XCTFail() } catch { XCTAssertEqual(error as? AppError, .cancelled) }
        let inflight = await api.prompts.inflightCount
        XCTAssertEqual(inflight, 0)
        fake.release()
    }

    func testOneWaiterCancelledOtherStillGetsResult() async throws {
        let fake = SlowChannels(hold: true)
        let api = ApiGateway(transport: fake)
        let a = Task { try await api.restore.call("ccm:run-state") }
        let b = Task { try await api.restore.call("ccm:run-state") }
        while await api.restore.inflightCount < 1 { await Task.yield() }
        try await Task.sleep(nanoseconds: 50_000_000)
        a.cancel()
        do { _ = try await a.value; XCTFail() } catch { XCTAssertEqual(error as? AppError, .cancelled) }
        fake.release()
        let rb = try await b.value
        XCTAssertEqual(rb, .string("ccm:run-state"))
        XCTAssertEqual(fake.calls("ccm:run-state"), 1)
    }

    func testAlreadyCancelledTaskNeverCallsTransport() async {
        let fake = SlowChannels()
        let api = ApiGateway(transport: fake)
        let t = Task {
            withUnsafeCurrentTask { $0?.cancel() }
            return try await api.shell.call("ccm:locale", [.string("vi")])
        }
        do { _ = try await t.value; XCTFail() } catch { XCTAssertEqual(error as? AppError, .cancelled) }
        XCTAssertEqual(fake.calls("ccm:locale"), 0)
    }
}
