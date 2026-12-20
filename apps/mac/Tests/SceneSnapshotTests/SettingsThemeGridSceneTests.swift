import XCTest
import SwiftUI
@testable import OrreryBridge
@testable import OrreryUI
@testable import FeatureSettings

@MainActor
final class SettingsThemeGridSceneTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    func testSettingsThemeGrid() async {
        await SceneHarness.run(SceneSpec(id: "settings-theme-grid", longText: true)) { _, _ in
            let d = SnapDefaults.make("scene-grid")
            let m = SettingsModel(theme: ThemeStore(defaults: d, override: ThemeId.galaxy.rawValue), defaults: d)
            m.page = .appearance
            return SettingsView(model: m)
        }
    }
}
