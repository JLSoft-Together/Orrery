#if ORRERY_E2E
import XCTest
@testable import AppShell
import E2EBridge
import OrreryBridge
import OrreryUI
import Router

@MainActor
final class E2EPrefsTests: XCTestCase {
    private func makeApp() -> AppModel {
        let suite = "e2e.prefs.\(UUID().uuidString)"
        let d = UserDefaults(suiteName: suite)!
        addTeardownBlock { d.removePersistentDomain(forName: suite) }
        return AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
    }

    func testThemeAndLocaleGoThroughTheAppStores() throws {
        let app = makeApp()
        let before = L.language
        defer { L.language = before }
        XCTAssertEqual(try E2EPrefs.set("theme", value: .string("orrery-light"), app: app).string, app.theme.id.rawValue)
        XCTAssertFalse(app.theme.followSystem)
        XCTAssertEqual(try E2EPrefs.set("locale", value: .string("vi"), app: app).string, "vi")
        XCTAssertEqual(app.settings.language, .vi)
        XCTAssertEqual(L.language, .vi)
        XCTAssertEqual(try E2EPrefs.get("locale", app: app).string, "vi")
    }

    func testBadKeysAndValuesAreRejected() {
        let app = makeApp()
        let before = app.theme.id
        for (key, value) in [("token", JSONValue.string("x")), ("theme", .string("no-such-theme")), ("locale", .string("fr")), ("theme", .number(1))] {
            do throws(E2EFailure) {
                _ = try E2EPrefs.set(key, value: value, app: app)
                XCTFail("expected failure for \(key)")
            } catch {
                XCTAssertEqual(error.code, .badArgs)
            }
        }
        XCTAssertEqual(app.theme.id, before)
    }

    func testAppNotReady() {
        do throws(E2EFailure) {
            _ = try E2EPrefs.get("theme", app: nil)
            XCTFail("expected failure")
        } catch {
            XCTAssertEqual(error.code, .notFound)
        }
    }
}
#endif
