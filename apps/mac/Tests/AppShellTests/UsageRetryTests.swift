import XCTest
import OrreryBridge
import OrreryUI
@testable import Router
@testable import AppShell

final class RecordingFeed: DerivedFeed, @unchecked Sendable {
    private let lock = NSLock()
    private var queries: [String] = []

    var usageQueries: [String] {
        lock.lock()
        defer { lock.unlock() }
        return queries
    }

    func frames() -> AsyncStream<CoreDerived> { AsyncStream { $0.finish() } }
    func setRailContext(_ json: String?) {}
    func setInboxContext(_ json: String) {}
    func setUsageQuery(_ json: String) {
        lock.lock()
        queries.append(json)
        lock.unlock()
    }
}

struct FeedSource: SessionSource {
    let label = "feed"
    let feed: RecordingFeed
    var derived: (any DerivedFeed)? { feed }
    func updates() -> AsyncStream<SourceUpdate> { AsyncStream { $0.finish() } }
    func send(_ text: String) async {}
}

@MainActor
final class UsageRetryTests: XCTestCase {
    private func app(_ suite: String, feed: RecordingFeed) -> AppModel {
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        return AppModel(monitor: MonitorStore(source: FeedSource(feed: feed)), theme: ThemeStore(defaults: d), defaults: d)
    }

    func testRetryUsagePushesContextAgainEvenWhenUnchanged() {
        let feed = RecordingFeed()
        let a = app("usage.retry.push", feed: feed)
        a.pushCoreContexts()
        let first = feed.usageQueries.count
        XCTAssertEqual(first, 1)
        a.pushCoreContexts()
        XCTAssertEqual(feed.usageQueries.count, first)
        a.retryUsage()
        XCTAssertEqual(feed.usageQueries.count, first + 1)
        XCTAssertEqual(feed.usageQueries.last, feed.usageQueries.first)
    }

    func testRetryUsageResetsCachedContextWithoutFeed() {
        let a = AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: UserDefaults(suiteName: "usage.retry.nofeed")!), defaults: UserDefaults(suiteName: "usage.retry.nofeed")!)
        a.lastContexts.usage = "stale"
        a.retryUsage()
        XCTAssertEqual(a.lastContexts.usage, "")
    }

    func testInboxAnchorResetsOnClose() {
        let s = ShellChrome(defaults: UserDefaults(suiteName: "usage.inbox.anchor")!)
        s.openInbox(anchor: .titleBar)
        XCTAssertTrue(s.inboxOpen)
        XCTAssertEqual(s.inboxAnchor, .titleBar)
        s.toggleInbox(anchor: .titleBar)
        XCTAssertFalse(s.inboxOpen)
        XCTAssertEqual(s.inboxAnchor, .statusBar)
        s.toggleInbox(anchor: .statusBar)
        s.toggleInbox(anchor: .titleBar)
        XCTAssertTrue(s.inboxOpen)
        XCTAssertEqual(s.inboxAnchor, .titleBar)
    }
}
