import OrreryBridge
import OrreryUI
import XCTest
@testable import Router

@MainActor
final class LocalePushTests: XCTestCase {
    private func app(_ fake: FakeChannels) -> AppModel {
        let d = UserDefaults(suiteName: "locale-\(UUID().uuidString)")!
        let a = AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
        a.channels.channels = fake
        return a
    }

    private func waitCalls(_ fake: FakeChannels, _ n: Int) async {
        for _ in 0..<200 where fake.called("ccm:locale") < n { try? await Task.sleep(for: .milliseconds(10)) }
    }

    private func postLocaleChange() async {
        NotificationCenter.default.post(name: NSLocale.currentLocaleDidChangeNotification, object: nil)
        try? await Task.sleep(for: .milliseconds(50))
    }

    override func tearDown() async throws {
        L.language = .system
    }

    func testPushSendsResolvedLocaleCode() async {
        let fake = FakeChannels(["ccm:locale": .bool(true)])
        let a = app(fake)
        L.language = .vi
        a.pushLocale()
        await waitCalls(fake, 1)
        XCTAssertEqual(fake.calls.last?.0, "ccm:locale")
        XCTAssertEqual(fake.calls.last?.1, [.string("vi")])
    }

    func testChangingLanguageInSettingsPushesNewLocale() async {
        let fake = FakeChannels(["ccm:locale": .bool(true)])
        let a = app(fake)
        a.settings.language = .en
        await waitCalls(fake, 1)
        XCTAssertEqual(fake.calls.last?.1, [.string("en")])
        a.settings.language = .vi
        await waitCalls(fake, 2)
        XCTAssertEqual(fake.calls.last?.1, [.string("vi")])
    }

    func testSameLocaleIsNotSentTwice() async {
        let fake = FakeChannels(["ccm:locale": .bool(true)])
        let a = app(fake)
        L.language = .vi
        a.pushLocale()
        a.pushLocale()
        await a.localeSync.settle()
        a.pushLocale()
        await a.localeSync.settle()
        XCTAssertEqual(fake.called("ccm:locale"), 1)
    }

    func testRapidChangesArriveInOrderAndLastWins() async {
        let fake = FakeChannels(["ccm:locale": .bool(true)])
        let a = app(fake)
        L.language = .vi
        a.pushLocale()
        L.language = .en
        a.pushLocale()
        L.language = .vi
        a.pushLocale()
        await a.localeSync.settle()
        let sent = fake.calls.filter { $0.0 == "ccm:locale" }.map(\.1)
        XCTAssertEqual(sent.last, [.string("vi")])
        XCTAssertLessThanOrEqual(sent.count, 3)
        XCTAssertEqual(a.localeSync.sent, "vi")
    }

    func testFailureClearsSentAndRetriesOnce() async {
        let fake = FakeChannels()
        fake.fail("ccm:locale", .offline)
        let a = app(fake)
        L.language = .vi
        a.pushLocale()
        await a.localeSync.settle()
        XCTAssertNil(a.localeSync.sent)
        XCTAssertTrue(a.localeSync.failed)
        fake.set("ccm:locale", .bool(true))
        a.retryLocaleIfFailed()
        await a.localeSync.settle()
        XCTAssertEqual(fake.called("ccm:locale"), 2)
        XCTAssertEqual(a.localeSync.sent, "vi")
        a.retryLocaleIfFailed()
        await a.localeSync.settle()
        XCTAssertEqual(fake.called("ccm:locale"), 2)
    }

    func testRetriesAreCapped() async {
        let fake = FakeChannels()
        fake.fail("ccm:locale", .offline)
        let a = app(fake)
        L.language = .en
        a.pushLocale()
        await a.localeSync.settle()
        for _ in 0..<10 {
            a.retryLocaleIfFailed()
            await a.localeSync.settle()
        }
        XCTAssertEqual(fake.called("ccm:locale"), 1 + LocaleSync.maxRetries)
    }

    func testSuccessResetsRetryBudget() async {
        let fake = FakeChannels()
        fake.fail("ccm:locale", .offline)
        let a = app(fake)
        L.language = .en
        a.pushLocale()
        await a.localeSync.settle()
        for _ in 0..<LocaleSync.maxRetries {
            a.retryLocaleIfFailed()
            await a.localeSync.settle()
        }
        fake.set("ccm:locale", .bool(true))
        L.language = .vi
        a.pushLocale()
        await a.localeSync.settle()
        XCTAssertEqual(a.localeSync.sent, "vi")
        fake.fail("ccm:locale", .offline)
        L.language = .en
        a.pushLocale()
        await a.localeSync.settle()
        let before = fake.called("ccm:locale")
        a.retryLocaleIfFailed()
        await a.localeSync.settle()
        XCTAssertEqual(fake.called("ccm:locale"), before + 1)
    }

    func testStaleFailureDoesNotMarkNewerPushFailed() async {
        let fake = FakeChannels(["ccm:locale": .bool(true)])
        let a = app(fake)
        L.language = .vi
        a.pushLocale()
        L.language = .en
        a.pushLocale()
        L.language = .vi
        a.pushLocale()
        await a.localeSync.settle()
        XCTAssertFalse(a.localeSync.failed)
        XCTAssertEqual(a.localeSync.sent, "vi")
    }

    func testHangingCallTimesOutAndDoesNotBlockLaterPush() async {
        let hang = HangingChannels()
        let a = app(FakeChannels())
        a.channels.channels = hang
        a.localeSync.callTimeout = .milliseconds(150)
        L.language = .vi
        a.pushLocale()
        L.language = .en
        a.pushLocale()
        await a.localeSync.settle()
        XCTAssertTrue(a.localeSync.failed)
        XCTAssertNil(a.localeSync.sent)
    }

    func testSystemLocaleChangeRepushesOnlyForSystemLanguage() async {
        let fake = FakeChannels(["ccm:locale": .bool(true)])
        let a = app(fake)
        L.language = .system
        a.startLocaleSync()
        await a.localeSync.settle()
        XCTAssertEqual(fake.called("ccm:locale"), 1)
        await postLocaleChange()
        await a.localeSync.settle()
        XCTAssertEqual(fake.called("ccm:locale"), 1)
        a.localeSync.sent = "xx"
        await postLocaleChange()
        await a.localeSync.settle()
        XCTAssertEqual(fake.called("ccm:locale"), 2)
        L.language = .vi
        a.localeSync.sent = "xx"
        await postLocaleChange()
        await a.localeSync.settle()
        XCTAssertEqual(fake.called("ccm:locale"), 2)
    }

    func testSystemLanguageResolvesToEnOrVi() async {
        let fake = FakeChannels(["ccm:locale": .bool(true)])
        let a = app(fake)
        L.language = .system
        a.pushLocale()
        await waitCalls(fake, 1)
        guard case .string(let code)? = fake.calls.last?.1.first else { return XCTFail("no locale sent") }
        XCTAssertTrue(["en", "vi"].contains(code))
    }
}

private struct HangingChannels: Channels {
    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        try? await Task.sleep(for: .seconds(60))
        return .success(.bool(true))
    }
}
