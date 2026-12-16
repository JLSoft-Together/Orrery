import XCTest
import Synchronization
@preconcurrency import OrreryFFI
@testable import OrreryBridge

final class TokenProbeChannels: Channels, @unchecked Sendable {
    let seen = Mutex<CancelToken?>(nil)
    let reply: Result<JSONValue, ChannelError>

    init(reply: Result<JSONValue, ChannelError> = .success(.null)) { self.reply = reply }

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> { reply }

    func call(_ channel: String, _ args: [JSONValue], cancel: CancelToken?) async -> Result<JSONValue, ChannelError> {
        seen.withLock { $0 = cancel }
        while let cancel, !cancel.isCancelled() { try? await Task.sleep(for: .milliseconds(5)) }
        return reply
    }
}

final class ApiWireTests: XCTestCase {
    func testApiErrorMapsToTypedChannelError() {
        XCTAssertEqual(IpcReply.error(OrreryError.Api(code: "denied", detail: nil)), .api(.denied))
        XCTAssertEqual(IpcReply.error(OrreryError.Api(code: "failed", detail: "boom")), .api(.failed("boom")))
        XCTAssertEqual(IpcReply.error(OrreryError.Api(code: "cancelled", detail: nil)), .api(.cancelled))
        XCTAssertEqual(IpcReply.error(OrreryError.Api(code: "zzz", detail: nil)), .api(.unknown))
    }

    func testUnavailableKeepsStringFallback() {
        XCTAssertEqual(IpcReply.error(OrreryError.Unavailable(reason: "not ported: ccm:x")), .notPorted("ccm:x"))
        XCTAssertEqual(IpcReply.error(OrreryError.Unavailable(reason: "boom")), .failed("boom"))
    }

    func testAppErrorFromApiChannelError() {
        XCTAssertEqual(AppError(channel: .api(.busy)), .busy)
        XCTAssertEqual(ChannelError.api(.busy).key, "api.busy")
        XCTAssertEqual(ChannelError.api(.failed("x")).detail, "x")
        XCTAssertEqual(ChannelError.api(.denied).detail, "")
    }

    func testGatewayDomainPassesCancelTokenAndCancels() async throws {
        let probe = TokenProbeChannels()
        let api = ApiGateway(transport: probe)
        let t = Task { try await api.prompts.call("ccm:prompts-get") }
        while probe.seen.withLock({ $0 }) == nil { await Task.yield() }
        let token = try XCTUnwrap(probe.seen.withLock { $0 })
        XCTAssertFalse(token.isCancelled())
        t.cancel()
        do { _ = try await t.value; XCTFail() } catch { XCTAssertEqual(error as? AppError, .cancelled) }
        while !token.isCancelled() { await Task.yield() }
    }

    func testTypedApiErrorSurfacesWithoutStringGuess() async {
        let probe = TokenProbeChannels(reply: .failure(.api(.busy)))
        let api = ApiGateway(transport: probe)
        let t = Task { try await api.prompts.call("ccm:prompts-get") }
        while probe.seen.withLock({ $0 }) == nil { await Task.yield() }
        probe.seen.withLock { $0?.cancel() }
        do { _ = try await t.value; XCTFail() } catch { XCTAssertEqual(error as? AppError, .busy) }
    }

    func testGatewayChannelsRoutesPromptsAndMapsErrors() async {
        let base = SlowChannels()
        base.replies["ccm:locale"] = .success(.string("base"))
        let inner = SlowChannels()
        inner.replies["ccm:prompts-get"] = .failure(.api(.denied))
        let api = ApiGateway(transport: inner)
        let routed = GatewayChannels(base: base, domains: [api.prompts])
        let other = await routed.call("ccm:locale", [])
        XCTAssertEqual(other, .success(.string("base")))
        XCTAssertEqual(base.calls("ccm:locale"), 1)
        let denied = await routed.call("ccm:prompts-get", [])
        XCTAssertEqual(denied, .failure(.api(.denied)))
        XCTAssertEqual(base.calls("ccm:prompts-get"), 0)
        inner.replies["ccm:prompts-get"] = .failure(.notPorted("ccm:prompts-get"))
        let missing = await routed.call("ccm:prompts-get", [])
        XCTAssertEqual(missing, .failure(.notPorted("ccm:prompts-get")))
        inner.replies["ccm:prompts-get"] = .failure(.offline)
        let offline = await routed.call("ccm:prompts-get", [])
        XCTAssertEqual(offline, .failure(.offline))
    }

    func testDefaultCancelOverloadForwardsToPlainCall() async {
        let fake = SlowChannels()
        fake.replies["ccm:x"] = .success(.number(1))
        let r = await fake.call("ccm:x", [], cancel: nil)
        XCTAssertEqual(r, .success(.number(1)))
    }
}
