import XCTest
import FeatureWorkspace
import OrreryBridge
@testable import FeatureFiles
@testable import OrreryUI
@testable import Router

final class MemoryDisk: Channels, @unchecked Sendable {
    private let lock = NSLock()
    private var files: [String: (String, Double)] = [:]
    private var refuse = false
    private var stepped = 1000.0

    func put(_ path: String, _ text: String) { lock.withLock { files[path] = (text, 1) } }
    func text(_ path: String) -> String? { lock.withLock { files[path]?.0 } }
    func refuseWrites(_ on: Bool) { lock.withLock { refuse = on } }

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        lock.withLock {
            switch channel {
            case "ccm:read-file":
                guard let path = args.first?.string, let f = files[path] else { return .success(.object(["kind": .string("missing")])) }
                return .success(.object(["kind": .string("text"), "text": .string(f.0), "size": .number(Double(f.0.utf8.count)), "mtimeMs": .number(f.1)]))
            case "ccm:file-write":
                guard !refuse, let path = args.first?["path"]?.string, let text = args.first?["text"]?.string else {
                    return .success(.object(["ok": .bool(false), "error": .string("denied")]))
                }
                stepped += 1000
                files[path] = (text, stepped)
                return .success(.object(["ok": .bool(true), "mtimeMs": .number(stepped)]))
            default: return .success(.bool(true))
            }
        }
    }
}

private struct MemoryFiles: FileSource {
    let disk: MemoryDisk

    func list(_ dir: String) async throws -> [FileEntry] { [] }
    func read(_ path: String, limit: Int) async throws -> FileReadResult { .text(disk.text(path) ?? "") }
}

@MainActor
final class EditorGateTests: XCTestCase {
    private let disk = MemoryDisk()

    private func makeApp() -> AppModel {
        let suite = "editor.gate.\(UUID().uuidString)"
        let d = UserDefaults(suiteName: suite)!
        addTeardownBlock { d.removePersistentDomain(forName: suite) }
        let app = AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d, files: MemoryFiles(disk: disk))
        app.channels.channels = disk
        return app
    }

    private func until(_ what: String, line: UInt = #line, _ ok: () -> Bool) async {
        for _ in 0..<400 {
            if ok() { return }
            try? await Task.sleep(for: .milliseconds(5))
        }
        XCTFail("timeout: \(what)", line: line)
    }

    private func dirtyTab(_ app: AppModel, _ root: String) async throws -> (String, FileEdit) {
        let path = root + "/a.txt"
        disk.put(path, "disk")
        app.openTool(.files, cwd: root)
        let tab = try XCTUnwrap(app.workspace.layout.allTabs.first { $0.source == .files && $0.cwd == root })
        return (tab.id, try await dirty(app.filesModel(for: tab), path))
    }

    private func dirty(_ model: FilesModel, _ path: String) async throws -> FileEdit {
        await model.open(path)
        await model.startEdit()
        let e = try XCTUnwrap(model.edit)
        await until("first check") { !e.checking }
        e.editor.core.textView.insertText("new ", replacementRange: NSRange(location: 0, length: 0))
        XCTAssertTrue(e.isDirty)
        return e
    }

    private func has(_ app: AppModel, _ id: String) -> Bool { app.workspace.layout.allTabs.contains { $0.id == id } }

    func testClosingATabWaitsForSaveDiscardOrCancel() async throws {
        let app = makeApp()
        let (id, e) = try await dirtyTab(app, "/w/one")
        app.page = .orbit
        app.closeTab(id)
        XCTAssertTrue(has(app, id))
        XCTAssertEqual(app.page, .workspace)
        XCTAssertEqual(app.workspace.focusedTab?.id, id)
        XCTAssertEqual(e.leave, .tab)
        e.leaveCancel()
        XCTAssertTrue(has(app, id) && app.filesModel(tabId: id)?.edit === e && e.isDirty)
        app.closeTab(id)
        disk.refuseWrites(true)
        e.leaveSave()
        await until("failed") { e.note != nil }
        XCTAssertTrue(has(app, id))
        disk.refuseWrites(false)
        e.leaveSave()
        await until("closed") { !self.has(app, id) }
        XCTAssertEqual(disk.text("/w/one/a.txt"), "new disk")
        XCTAssertNil(app.filesModel(tabId: id))
    }

    func testDiscardClosesWithoutWriting() async throws {
        let app = makeApp()
        let (id, e) = try await dirtyTab(app, "/w/one")
        app.closeTab(id)
        e.leaveDiscard()
        XCTAssertFalse(has(app, id))
        XCTAssertEqual(disk.text("/w/one/a.txt"), "disk")
    }

    func testClosingManyTabsClosesNothingUntilEveryFileIsAnswered() async throws {
        let app = makeApp()
        let shell = app.workspace.layout.openShell(title: "sh", cwd: "/w")
        let (a, ea) = try await dirtyTab(app, "/w/one")
        let (b, eb) = try await dirtyTab(app, "/w/two")
        app.requestClose([shell, a, b])
        XCTAssertEqual(ea.leave, .tab)
        XCTAssertNil(eb.leave)
        ea.leaveSave()
        await until("second asked") { eb.leave == .tab }
        XCTAssertTrue(has(app, shell) && has(app, a) && has(app, b))
        eb.leaveCancel()
        XCTAssertTrue(has(app, shell) && has(app, a) && has(app, b))
        XCTAssertTrue(eb.isDirty)
        app.requestClose([shell, a, b])
        eb.leaveDiscard()
        XCTAssertFalse(has(app, shell) || has(app, a) || has(app, b))
        XCTAssertEqual(disk.text("/w/one/a.txt"), "new disk")
        XCTAssertEqual(disk.text("/w/two/a.txt"), "disk")
    }

    func testBulkCloseConfirmStillGoesThroughTheGate() async throws {
        let app = makeApp()
        let (id, e) = try await dirtyTab(app, "/w/one")
        app.requestCloseTabs([id], sessions: 1)
        guard case .confirm(let request) = app.overlay else { return XCTFail("no confirm") }
        request.run()
        XCTAssertTrue(has(app, id))
        XCTAssertEqual(e.leave, .tab)
    }

    func testApplyingALayoutWaitsToo() async throws {
        let app = makeApp()
        app.workspace.layout.openShell(title: "saved", cwd: "/w")
        let saved = app.workspace.layout.snapshot(name: "s")
        let (id, e) = try await dirtyTab(app, "/w/one")
        app.openLayout(saved)
        XCTAssertTrue(has(app, id))
        XCTAssertEqual(e.leave, .tab)
        e.leaveCancel()
        XCTAssertTrue(has(app, id) && e.isDirty)
        app.openLayout(saved)
        e.leaveSave()
        await until("applied") { !self.has(app, id) }
        XCTAssertEqual(disk.text("/w/one/a.txt"), "new disk")
        XCTAssertEqual(app.workspace.layout.allTabs.map(\.title), ["saved"])
    }

    func testAPaletteFileDoesNotReplaceADirtyOne() async throws {
        let app = makeApp()
        let (id, e) = try await dirtyTab(app, "/w/one")
        disk.put("/w/one/b.txt", "bee")
        app.openPaletteFile("b.txt", root: "/w/one")
        await until("asked") { e.leave == .open("/w/one/b.txt") }
        XCTAssertEqual(app.filesModel(tabId: id)?.openPath, "/w/one/a.txt")
        XCTAssertTrue(e.isDirty)
    }

    func testSidePanelsKeepDirtyModelsAndDropCleanOnes() async throws {
        let app = makeApp()
        func side(_ n: Int) -> PaneTab { app.sideTab(.files, root: "/p\(n)") }
        disk.put("/p0/a.txt", "disk")
        let kept = app.filesModel(for: side(0))
        let e = try await dirty(kept, "/p0/a.txt")
        app.toolModels.keepSide(side(0).id)
        let clean = app.filesModel(for: side(1))
        for n in 1...10 {
            _ = app.filesModel(for: side(n))
            app.toolModels.keepSide(side(n).id)
        }
        XCTAssertTrue(app.filesModel(tabId: side(0).id) === kept)
        XCTAssertTrue(e.isDirty)
        XCTAssertNil(app.filesModel(tabId: side(1).id))
        XCTAssertTrue(clean.closed)
        XCTAssertNotNil(app.filesModel(tabId: side(10).id))
        app.toolModels.drop(side(0).id)
        XCTAssertTrue(app.filesModel(tabId: side(0).id) === kept)
        XCTAssertEqual(app.editorDesk.dirtyCount, 1)
        e.save()
        await until("clean") { !e.isDirty }
        app.toolModels.drop(side(0).id)
        XCTAssertNil(app.filesModel(tabId: side(0).id))
    }

    func testAutosavePrefsComeFromSettings() {
        let app = makeApp()
        XCTAssertEqual(app.editorDesk.autoSave(), AutoSavePrefs(mode: app.settings.prefs.choice("autoSave"), delayMs: app.settings.prefs.count("autoSaveDelay")))
    }
}
