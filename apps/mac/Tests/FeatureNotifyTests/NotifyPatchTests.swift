import XCTest
import OrreryBridge
@testable import FeatureSettings

@MainActor
final class NotifyPatchTests: XCTestCase {
    private func store(_ name: String) -> SettingsPrefStore {
        let d = UserDefaults(suiteName: name)!
        d.removePersistentDomain(forName: name)
        return SettingsPrefStore(defaults: d)
    }

    private func wire(_ patch: NotifyPatch) -> [String: Any] {
        let data = Data(ClientCommand.notifyUpdate(patch).json.utf8)
        return (try? JSONSerialization.jsonObject(with: data)) as? [String: Any] ?? [:]
    }

    func testUntouchedPrefsSendNothing() {
        let s = store("notify.patch.empty")
        XCTAssertTrue(s.notifyPatch.isEmpty)
        XCTAssertNil(s.takeNotifyPatch())
    }

    func testStoredSwitchesReachTheCoreWireOnce() {
        let s = store("notify.patch.wire")
        var changes = 0
        s.onNotifyChange = { changes += 1 }
        s.setFlag("toast", false)
        s.setFlag("toastDone", false)
        s.setFlag("quiet", true)
        s.setTime("quietFrom", "23:00")
        s.setCount("stuck", 15)
        s.setCount("idle", 30)
        XCTAssertEqual(changes, 6)
        let patch = s.takeNotifyPatch()
        XCTAssertEqual(patch, NotifyPatch(toast: false, kinds: ["done": false], quiet: NotifyQuiet(enabled: true, from: "23:00", to: "07:00"), stuckMinutes: 15, idleMinutes: 30))
        let o = wire(patch ?? NotifyPatch())
        XCTAssertEqual(o["type"] as? String, "notify.update")
        XCTAssertEqual(o["toast"] as? Bool, false)
        XCTAssertEqual((o["kinds"] as? [String: Bool])?["done"], false)
        XCTAssertEqual((o["quiet"] as? [String: Any])?["to"] as? String, "07:00")
        XCTAssertEqual(o["stuckMinutes"] as? Int, 15)
        XCTAssertNil(s.takeNotifyPatch())
        s.forgetNotifySent()
        XCTAssertEqual(s.takeNotifyPatch(), patch)
    }
}
