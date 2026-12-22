import XCTest
import OrreryBridge
@testable import FeatureDisk

@MainActor
final class DiskModelTests: XCTestCase {
    private func make(_ fake: FakeChannels = FakeChannels(DiskFixtures.replies)) -> (DiskModel, FakeChannels) {
        (DiskModel(hub: ChannelHub(channels: fake)), fake)
    }

    private func deleteArgs(_ fake: FakeChannels) -> [[JSONValue]] {
        fake.calls.filter { $0.0 == "ccm:diskmap-delete" }.map(\.1)
    }

    func testReloadOpensFirstVolume() async {
        let (m, fake) = make()
        await m.reload()
        XCTAssertEqual(m.path, "/")
        XCTAssertEqual(m.children.value?.items.count, 9)
        XCTAssertEqual(fake.called("ccm:diskmap-volumes"), 1)
        XCTAssertTrue(m.available)
    }

    func testNoDeleteCommandWithoutAnExplicitDeleteAction() async {
        let (m, fake) = make()
        await m.reload()
        m.toggle("/Users/demo/backup.zip")
        m.clearSelection()
        await m.delete(permanent: false)
        XCTAssertEqual(fake.called("ccm:diskmap-delete"), 0)
        XCTAssertFalse(m.canDelete)
    }

    func testDeleteSendsExactSelectionAndShowsEachFailure() async {
        let fake = FakeChannels(DiskFixtures.replies)
        fake.set("ccm:diskmap-delete", .object(["done": .array([.object(["path": .string("/Users/demo/backup.zip"), "size": .number(5)])]), "failed": .array([.object(["path": .string("/Users/demo/demo.mov"), "reason": .string("EPERM")])]), "freed": .number(5), "permanent": .bool(true)]))
        let (m, _) = make(fake)
        await m.reload()
        m.toggle("/Users/demo/backup.zip")
        m.toggle("/Users/demo/demo.mov")
        await m.delete(permanent: true)
        XCTAssertEqual(deleteArgs(fake), [DiskDTO.deleteArgs(paths: ["/Users/demo/backup.zip", "/Users/demo/demo.mov"], permanent: true)])
        XCTAssertEqual(m.outcome.result?.failed.map(\.path), ["/Users/demo/demo.mov"])
        XCTAssertEqual(m.selected, ["/Users/demo/demo.mov"])
    }

    func testDeleteAbortsWhenASelectedItemIsNoLongerShown() async {
        let (m, fake) = make()
        await m.reload()
        m.toggle("/Users/demo/Library")
        m.toggle("/gone")
        await m.delete(permanent: false)
        XCTAssertEqual(fake.called("ccm:diskmap-delete"), 0)
        XCTAssertEqual(m.note, .listChanged)
        XCTAssertFalse(m.selected.contains("/gone"))
    }

    func testDeclinedCoreConfirmKeepsSelectionAndReportsCancel() async {
        let fake = FakeChannels(DiskFixtures.replies)
        fake.set("ccm:diskmap-delete", .object(["done": .array([]), "failed": .array([]), "freed": .number(0), "permanent": .bool(false), "cancelled": .bool(true)]))
        let (m, _) = make(fake)
        await m.reload()
        m.toggle("/Users/demo/Library")
        await m.delete(permanent: false)
        XCTAssertEqual(m.note, .cancelled)
        XCTAssertNil(m.outcome.result)
        XCTAssertEqual(m.selected, ["/Users/demo/Library"])
    }

    func testNotPortedDisablesEverything() async {
        let (m, fake) = make(FakeChannels())
        await m.reload()
        XCTAssertEqual(m.unavailable, .notPorted("ccm:diskmap-volumes"))
        XCTAssertFalse(m.available)
        XCTAssertFalse(m.canScan)
        XCTAssertFalse(m.canDelete)
        XCTAssertFalse(m.volumes.isLoading)
        m.toggle("/x")
        await m.delete(permanent: false)
        XCTAssertEqual(fake.called("ccm:diskmap-delete"), 0)
        await m.reveal("/x")
        XCTAssertEqual(fake.called("ccm:diskmap-reveal"), 0)
        await m.scan()
        XCTAssertEqual(fake.called("ccm:diskmap-scan"), 0)
    }

    func testOfflineIsUnavailable() async {
        let m = DiskModel(hub: ChannelHub(channels: OfflineChannels()))
        await m.reload()
        XCTAssertEqual(m.unavailable, .offline)
    }

    func testSearchNeedsTwoCharsAndReturnsResults() async {
        let (m, fake) = make()
        await m.reload()
        m.query = "b"
        await m.search()
        XCTAssertEqual(fake.called("ccm:diskmap-search"), 0)
        XCTAssertFalse(m.searching)
        m.query = "backup"
        await m.search()
        XCTAssertTrue(m.searching)
        XCTAssertEqual(m.results.value?.items.count, 2)
    }

    func testPushedDiskEventsReachModelThroughBridge() async {
        let (m, _) = make()
        m.start()
        let bridge = ChannelEventBridge { [hub = m.hub] in hub.emit($0) }
        bridge.onEvent(name: ChannelEventBridge.diskProgressEvent, payloadJson: #"{"files":7,"bytes":512}"#)
        let deadline = Date().addingTimeInterval(5)
        while m.progress == nil && Date() < deadline { try? await Task.sleep(for: .milliseconds(20)) }
        XCTAssertEqual(m.progress?.files, 7)
        bridge.onEvent(name: ChannelEventBridge.diskDoneEvent, payloadJson: #"{"ok":true}"#)
        while m.progress != nil && Date() < deadline { try? await Task.sleep(for: .milliseconds(20)) }
        XCTAssertNil(m.progress)
        XCTAssertTrue(ChannelEventBridge.forwarded.contains(ChannelEventBridge.diskDoneEvent))
    }

    func testScanProgressAndDoneEvents() async {
        let (m, fake) = make()
        await m.reload()
        await m.scan()
        XCTAssertTrue(m.scanning)
        XCTAssertEqual(fake.called("ccm:diskmap-scan"), 1)
        m.hub.emit(ChannelEvent(name: "ccm:diskmap-progress", payload: .object(["files": .number(10), "bytes": .number(2048)])))
        XCTAssertEqual(m.progress?.files, 10)
        m.hub.emit(ChannelEvent(name: "diskmap-done", payload: .object(["ok": .bool(true)])))
        XCTAssertFalse(m.scanning)
        let deadline = Date().addingTimeInterval(5)
        while fake.called("ccm:diskmap-children") < 2 && Date() < deadline { try? await Task.sleep(for: .milliseconds(20)) }
        XCTAssertGreaterThanOrEqual(fake.called("ccm:diskmap-children"), 2)
    }

    func testScanRefusedClearsProgress() async {
        let fake = FakeChannels(DiskFixtures.replies)
        fake.set("ccm:diskmap-scan", .object(["started": .bool(false), "error": .string("busy")]))
        let (m, _) = make(fake)
        await m.reload()
        await m.scan()
        XCTAssertFalse(m.scanning)
        XCTAssertEqual(m.notice, "busy")
    }

    func testUpAndOpenClearSelection() async {
        let (m, _) = make()
        await m.reload()
        await m.open("/Users/demo")
        m.toggle("/Users/demo/Library")
        await m.up()
        XCTAssertEqual(m.path, "/Users")
        XCTAssertTrue(m.selected.isEmpty)
    }

    func testTreemapCellsMatchItems() async {
        let (m, _) = make()
        await m.reload()
        let items = m.children.value?.items ?? []
        let cells = DiskPresentation.cells(items, selected: ["/Users/demo/work"], size: CGSize(width: 800, height: 400))
        XCTAssertEqual(cells.count, items.count)
        XCTAssertEqual(cells.filter(\.selected).map(\.id), ["/Users/demo/work"])
    }
}
