import XCTest
import SwiftUI
@testable import OrreryBridge
@testable import OrreryUI
@testable import FeatureUsage

@MainActor
final class UsageSceneTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    private func rows(_ n: Int) -> [CoreProjectRow] {
        (0..<n).map { i in
            let id = "/work/app/project-\(String(format: "%02d", i))"
            let tokens = 4_000_000 - i * 150_000
            return CoreProjectRow(
                id: id, folders: 1, drive: "/", tokens: tokens, value: Double(tokens), models: 1 + i % 3, activeDays: 2 + i % 9, lastDay: "2026-12-\(String(format: "%02d", 20 - i % 15))",
                row: CoreUsageRow(id: id, messages: 10 + i, input: tokens, output: 0, cacheRead: 0, cacheWrite: 0, cost: i % 5 == 0 ? 0 : Double(tokens) / 1_000_000 * 3),
                unpriced: i % 5 == 0 ? 3 : 0
            )
        }
    }

    private func model() -> UsageModel {
        UsageModel(defaults: SnapDefaults.make("scene-usage"))
    }

    func testProjectTable() async {
        await SceneHarness.run(SceneSpec(id: "usage-project-table", width: 960, height: 640)) { _, _ in
            UsageProjectTable(model: model(), rows: rows(32), openPicker: {}).padding(Space.xxl)
        }
    }

    func testProjectPicker() async {
        await SceneHarness.run(SceneSpec(id: "usage-project-picker", width: 960, height: 640)) { _, _ in
            let m = model()
            m.project = "/work/app/project-02"
            return UsageProjectPicker(model: m, projects: rows(32).map(\.id), dismiss: {})
        }
    }
}
