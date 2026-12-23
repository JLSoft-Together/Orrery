import XCTest
@testable import FeatureNotify

final class NoticeQueueTests: XCTestCase {
    private actor Center {
        private(set) var log: [String] = []
        private var waiting: [CheckedContinuation<Void, Never>] = []
        private var open: Bool

        init(open: Bool = true) {
            self.open = open
        }

        func add(_ tag: String) async {
            if !open { await withCheckedContinuation { waiting.append($0) } }
            log.append("add \(tag)")
        }

        func remove(_ tag: String) {
            log.append("remove \(tag)")
        }

        func allow() {
            open = true
            waiting.forEach { $0.resume() }
            waiting = []
        }
    }

    private func queue(_ center: Center, slow: Duration = .zero) -> NoticeQueue {
        NoticeQueue(
            deliver: { notice in
                try? await Task.sleep(for: slow)
                await center.add(notice.tag ?? "")
            },
            remove: { await center.remove($0) }
        )
    }

    private func notice(_ tag: String) -> CoreNotice {
        CoreNotice(tag: tag, title: "t", body: "b")
    }

    func testAWithdrawNeverOvertakesThePostItTakesBack() async throws {
        let center = Center()
        let q = queue(center, slow: .milliseconds(80))
        q.post(notice("a"))
        q.withdraw(tag: "a")
        await q.flush()
        try await Task.sleep(for: .milliseconds(200))
        let log = await center.log
        XCTAssertEqual(log, ["add a", "remove a"])
    }

    @MainActor
    func testAPermissionPromptLeftOpenBlocksNeitherTheCallerNorLosesLaterNotices() async throws {
        let center = Center(open: false)
        let q = queue(center)
        q.post(notice("a"))
        q.withdraw(tag: "a")
        q.post(notice("b"))
        try await Task.sleep(for: .milliseconds(100))
        var log = await center.log
        XCTAssertEqual(log, [])
        await center.allow()
        await q.flush()
        try await Task.sleep(for: .milliseconds(100))
        log = await center.log
        XCTAssertEqual(log, ["add a", "remove a", "add b"])
    }
}
