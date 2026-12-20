import XCTest
import AppKit
import Synchronization
import OrreryUI
@testable import OrreryBridge
@testable import FeatureTerminal

private final class KillPane: HubPane {
    let killed = Mutex(0)
    func input(_ bytes: [UInt8]) -> Bool { true }
    func resize(cols: Int, rows: Int) {}
    func detach() {}
    func kill() { killed.withLock { $0 += 1 } }
    func bookmarks() -> [HubBookmark] { [] }
    func toggleBookmark(line: Int) -> HubBookmarkToggle? { nil }
    func setReadPaused(_ value: Bool) {}
}

private final class KillHub: TerminalHub {
    let pane = KillPane()
    let opens = Mutex<[HubOpen]>([])
    func open(_ what: HubOpen, cols: Int, rows: Int) async -> HubSession? {
        opens.withLock { $0.append(what) }
        return HubSession(pane: pane, events: AsyncStream<HubEvent> { _ in })
    }
    let owner = Mutex<String?>(nil)
    func ownerOf(_ pid: Int) async -> String? { owner.withLock { $0 } }
    func sendKeys(owner: String, bytes: [UInt8]) async -> Bool { true }
    func menuChoices(owner: String) async -> HubMenu? { nil }
    func answerMenu(owner: String, item: Int) async -> Bool { true }
}

@MainActor
final class ReloadMcpTests: XCTestCase {
    private let resume = HubOpen.agentResume(preset: "claude", cwd: "/w", model: nil, resume: "s1")

    private func waitOpens(_ hub: KillHub, _ n: Int) async {
        for _ in 0..<400 where hub.opens.withLock({ $0.count }) < n { try? await Task.sleep(nanoseconds: 5_000_000) }
        try? await Task.sleep(nanoseconds: 20_000_000)
    }

    func testRestartKillsPaneAndReopensWithResume() async {
        let hub = KillHub()
        let reg = TerminalRegistry()
        reg.hub = hub
        let palette = ThemeStore().palette
        _ = reg.view(for: "t", cwd: "/private/tmp", command: nil, processId: 7, palette: palette)
        await waitOpens(hub, 1)
        XCTAssertEqual(hub.opens.withLock { $0 }, [.shell(cwd: "/private/tmp")])
        XCTAssertTrue(reg.restart("t", open: resume))
        XCTAssertEqual(hub.pane.killed.withLock { $0 }, 1)
        XCTAssertEqual(reg.pendingReopen("t"), resume)
        _ = reg.view(for: "t", cwd: "/private/tmp", command: nil, processId: 7, palette: palette)
        await waitOpens(hub, 2)
        XCTAssertEqual(hub.opens.withLock { $0 }.last, resume)
        XCTAssertNil(reg.pendingReopen("t"))
        reg.closeAll()
    }

    func testRestartRefusesUnknownTabAndCloseDropsPending() async {
        let hub = KillHub()
        let reg = TerminalRegistry()
        reg.hub = hub
        XCTAssertFalse(reg.restart("none", open: resume))
        XCTAssertNil(reg.pendingReopen("none"))
        _ = reg.view(for: "t", cwd: "/private/tmp", command: nil, processId: 7, palette: ThemeStore().palette)
        await waitOpens(hub, 1)
        XCTAssertTrue(reg.restart("t", open: resume))
        reg.close("t")
        XCTAssertNil(reg.pendingReopen("t"))
    }

    func testAttachedPaneIsNotOwnedAndRestartNeverKillsIt() async {
        let hub = KillHub()
        hub.owner.withLock { $0 = "pty-elsewhere" }
        let reg = TerminalRegistry()
        reg.hub = hub
        _ = reg.view(for: "t", cwd: "/private/tmp", command: nil, processId: 7, palette: ThemeStore().palette)
        await waitOpens(hub, 1)
        XCTAssertEqual(hub.opens.withLock { $0 }, [.attach(id: "pty-elsewhere", view: false)])
        XCTAssertFalse(reg.isSpawned("t"))
        XCTAssertFalse(reg.restart("t", open: resume))
        XCTAssertEqual(hub.pane.killed.withLock { $0 }, 0)
        XCTAssertNil(reg.pendingReopen("t"))
        reg.closeAll()
        XCTAssertEqual(hub.pane.killed.withLock { $0 }, 0)
    }

    func testSpawnedPaneIsOwned() async {
        let hub = KillHub()
        let reg = TerminalRegistry()
        reg.hub = hub
        XCTAssertFalse(reg.isSpawned("t"))
        _ = reg.view(for: "t", cwd: "/private/tmp", command: nil, processId: 7, palette: ThemeStore().palette)
        await waitOpens(hub, 1)
        XCTAssertTrue(reg.isSpawned("t"))
        reg.closeAll()
    }

    func testResumeOpenCountsAsSpawned() {
        XCTAssertTrue(resume.spawned)
    }
}
