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
