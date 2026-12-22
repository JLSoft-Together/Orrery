import XCTest
import Synchronization
import OrreryBridge
@preconcurrency import OrreryFFI
@testable import AppShell
@testable import FeatureFiles
@testable import OrreryUI

private struct SplitChannels: Channels {
    let core: FfiChannels
    let disk: MemoryDisk

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        switch channel {
        case "ccm:read-file", "ccm:file-write", "ccm:watch", "ccm:unwatch": await disk.call(channel, args)
        default: await core.call(channel, args)
        }
    }
}

@MainActor
final class EditorCoreLiveTests: XCTestCase {
    func testTheRealCoreAsksOnceSavesThroughTheAppAndNeverBlocksTheMainThread() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-mac-quit-\(ProcessInfo.processInfo.processIdentifier)")
        try? FileManager.default.removeItem(at: dir)
        try FileManager.default.createDirectory(at: dir.appendingPathComponent("claude/projects"), withIntermediateDirectories: true)
        CoreEnv.apply([
            "CCM_DATA_DIR": dir.path, "CCM_PORT": String(Int.random(in: 47100...47900)), "CLAUDE_CONFIG_DIR": dir.appendingPathComponent("claude").path,
            "CCM_CODEX": "0", "CCM_VERIFY_PROCESSES": "0",
        ])
        let picks = Mutex<[UInt32]>([])
        let titles = Mutex<[[String]]>([])
        var hooks = MacUiHooks(show: {}, settings: {}, quit: {})
        hooks.badge = { _, _ in }
        hooks.attention = { _ in }
        hooks.confirm = { req in
            titles.withLock { $0.append(req.buttons) }
            return picks.withLock { $0.isEmpty ? req.cancel : $0.removeFirst() }
        }
        let host = try await CoreHost.prepare(version: "9.9.9", args: [])
        defer {
            host.shutdown()
            try? FileManager.default.removeItem(at: dir)
        }
        host.attach(ui: MacUi(hooks: hooks), fx: MacEffects(hooks: hooks))
        try host.boot()
        let slot = CoreSlot()
        await slot.set(host)
        let disk = MemoryDisk()
        disk.put("/w/a.txt", "disk")
        let hub = ChannelHub(channels: SplitChannels(core: FfiChannels(slot: slot), disk: disk))
        host.forwardChannelEvents(ChannelEventBridge.forwarded) { hub.emit($0) }
        defer { host.stopChannelEvents() }
        let desk = EditorDesk(hub: hub)
        let model = FilesModel(root: "/w", source: LocalFileSource(), desk: desk)
        await model.open("/w/a.txt")
        let reply = await hub.call("ccm:read-file", [.string("/w/a.txt")])
        let view = try XCTUnwrap(EditorDiskView.parse(try reply.get()))
        let edit = FileEdit(path: "/w/a.txt", view: view, root: "/w", hub: hub, autoSave: { AutoSavePrefs() })
        edit.onState = { desk.report() }
        model.edit = edit
        edit.editor.core.textView.insertText("new ", replacementRange: NSRange(location: 0, length: 0))
        XCTAssertTrue(edit.isDirty)

        func ask() async -> Bool? {
            let flushed = await desk.flush()
            XCTAssertTrue(flushed)
            let answer = Mutex<Bool?>(nil)
            guard host.confirmQuit({ ok in answer.withLock { $0 = ok } }) else { return nil }
            for _ in 0..<2000 {
                if let ok = answer.withLock({ $0 }) { return ok }
                try? await Task.sleep(for: .milliseconds(10))
            }
            return nil
        }

        picks.withLock { $0 = [2] }
        let cancelled = await ask()
        XCTAssertEqual(cancelled, false)
        XCTAssertEqual(titles.withLock { $0.count }, 1)
        XCTAssertEqual(titles.withLock { $0.first?.count }, 3)
        XCTAssertTrue(edit.isDirty)

        disk.refuseWrites(true)
        picks.withLock { $0 = [0] }
        let failed = await ask()
        XCTAssertEqual(failed, false)
        XCTAssertTrue(edit.isDirty)
        disk.refuseWrites(false)

        titles.withLock { $0 = [] }
        picks.withLock { $0 = [0] }
        let saved = await ask()
        XCTAssertEqual(saved, true)
        XCTAssertEqual(titles.withLock { $0.count }, 1)
        XCTAssertEqual(disk.text("/w/a.txt"), "new disk")
        XCTAssertFalse(edit.isDirty)

        titles.withLock { $0 = [] }
        let clean = await ask()
        XCTAssertEqual(clean, true)
        XCTAssertEqual(titles.withLock { $0.count }, 0)

        edit.editor.core.textView.insertText("more ", replacementRange: NSRange(location: 0, length: 0))
        picks.withLock { $0 = [1] }
        let discarded = await ask()
        XCTAssertEqual(discarded, true)
        XCTAssertEqual(disk.text("/w/a.txt"), "new disk")
        model.close()
    }
}
