import FeatureWorkspace
import OrreryBridge
import OrreryUI
import Router
import XCTest
@testable import AppShell

@MainActor
final class ChatPlanWiringTests: XCTestCase {
    func page(_ now: Double) -> JSONValue {
        let ms = { (s: Double) in Int((now + s) * 1000) }
        let text = #"{"ok":true,"gen":"g","items":[{"id":"u:1","seq":1,"k":"me","at":\#(ms(-310))},{"id":"p:1","seq":3,"k":"plan","at":\#(ms(-250)),"source":"desktop","done":1,"total":3,"subagents_running":1,"items":[{"text":"a","status":"done"},{"text":"b","status":"active"},{"text":"c","status":"pending"}]},{"id":"f:1","seq":2,"k":"files","at":\#(ms(-245)),"files":[{"path":"/x/a.swift","add":3,"del":1}]},{"id":"u:2","seq":50,"k":"me","at":\#(ms(-170))}]}"#
        return try! JSONDecoder().decode(JSONValue.self, from: Data(text.utf8))
    }

    func makeApp(_ fake: FakeChannels, now: Date) -> AppModel {
        let suite = "orrery.test.planwiring.\(UUID().uuidString)"
        let d = UserDefaults(suiteName: suite)!
        let app = AppModel(monitor: MonitorStore(source: FixtureSource(), seed: SampleData.snapshot(now: now)), theme: ThemeStore(defaults: d), defaults: d)
        app.channels.channels = fake
        return app
    }

    func testChatItemsGetPlanAndFilesCardsAfterFeedRefresh() async {
        let now = Date()
        let fake = FakeChannels()
        fake.set("ccm:chat", page(now.timeIntervalSince1970))
        let app = makeApp(fake, now: now)
        let ref = SessionRef(id: "t1")
        XCTAssertFalse(app.chatItems(ref).contains { if case .plan = $0.kind { true } else { false } })
        await app.refreshPlan(ref)
        let ids = app.chatItems(ref).map(\.id)
        XCTAssertEqual(ids.filter { $0.hasPrefix("plan:") || $0.hasPrefix("files:") }, ["plan:1", "files:1"])
        let at = ids.firstIndex(of: "plan:1")!
        XCTAssertEqual(ids[at - 1], "e5")
        XCTAssertEqual(app.localPlanProgress["t1"]?.label, "1/3")
        XCTAssertNil(app.localPlanProgress["t2"])
    }

    func testRemoteSessionHasNoCards() async {
        let now = Date()
        let fake = FakeChannels()
        fake.set("ccm:chat", page(now.timeIntervalSince1970))
        let app = makeApp(fake, now: now)
        await app.refreshPlan(SessionRef(machine: "peer", id: "t1"))
        XCTAssertEqual(fake.called("ccm:chat"), 0)
    }
}
