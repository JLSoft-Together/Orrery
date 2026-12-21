import XCTest
import OrreryBridge
@testable import FeatureRun

@MainActor
final class DeviceToolsB12Tests: XCTestCase {
    private func suite() -> UserDefaults { UserDefaults(suiteName: "devtools-b12-\(UUID().uuidString)")! }

    private func hub(_ replies: [String: JSONValue]) -> (ChannelHub, FakeChannels) {
        let fake = FakeChannels(replies)
        return (ChannelHub(channels: fake), fake)
    }

    private func ok(_ extra: [String: JSONValue]) -> JSONValue {
        var o = extra
        o["ok"] = .bool(true)
        return .object(o)
    }

    private func err(_ code: String, _ detail: String? = nil) -> JSONValue {
        var o: [String: JSONValue] = ["ok": .bool(false), "error": .string(code)]
        if let detail { o["detail"] = .string(detail) }
        return .object(o)
    }

    func testRecordStartStopSaveDiscard() async {
        let frame = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=="
        let (h, fake) = hub([
            "ccm:dev-rec-start": ok(["startedAt": .number(1_000), "limitMs": .number(180_000)]),
            "ccm:dev-rec-stop": ok(["token": .string("t"), "bytes": .number(2048), "durationMs": .number(5000), "frames": .array([.string(frame)]), "framesFailed": .number(0)]),
            "ccm:dev-rec-save": ok(["name": .string("screen-Pixel.mp4")]),
            "ccm:dev-rec-discard": .bool(true),
        ])
        let m = DeviceRecordModel(id: "abc", hub: h)
        await m.start()
        guard case .recording(_, let limit) = m.phase else { return XCTFail("phase") }
        XCTAssertEqual(limit, 180_000)
        await m.stop()
        guard case .stopped(let clip) = m.phase else { return XCTFail("phase") }
        XCTAssertEqual(clip.durationMs, 5000)
        XCTAssertNotNil(clip.preview)
        await m.save(device: "Pixel 7")
        guard case .stopped(let saved) = m.phase else { return XCTFail("phase") }
        XCTAssertEqual(saved.savedName, "screen-Pixel.mp4")
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:dev-rec-save" }?.1, [.string("t"), .string("screen-Pixel-7")])
        await m.end()
        XCTAssertEqual(fake.called("ccm:dev-rec-discard"), 1)
        XCTAssertEqual(m.phase, .idle)
    }

    func testRecordSaveCancelledIsSilentAndEndCancelsLive() async {
        let (h, fake) = hub([
            "ccm:dev-rec-start": ok(["startedAt": .number(1), "limitMs": .number(1000)]),
            "ccm:dev-rec-stop": ok(["token": .string("t"), "bytes": .number(1), "durationMs": .number(1), "frames": .array([]), "framesFailed": .number(0)]),
            "ccm:dev-rec-save": err("cancelled"), "ccm:dev-rec-cancel": ok([:]),
        ])
        let m = DeviceRecordModel(id: "abc", hub: h)
        await m.start()
        await m.end()
        XCTAssertEqual(fake.called("ccm:dev-rec-cancel"), 1)
        await m.start()
        await m.stop()
        await m.save(device: "x")
        XCTAssertNil(m.note)
        fake.set("ccm:dev-rec-save", err("record-failed", "disk full"))
        await m.save(device: "x")
        XCTAssertTrue(m.note?.contains("disk full") == true)
    }

    func testRecordStartFailure() async {
        let (h, _) = hub(["ccm:dev-rec-start": err("busy")])
        let m = DeviceRecordModel(id: "abc", hub: h)
        await m.start()
        guard case .failed = m.phase else { return XCTFail("phase") }
        XCTAssertFalse(m.isRecording)
    }

    func testUiTreeParseAndA11yRules() async {
        func node(_ parent: Int, _ depth: Int, _ cls: String, text: String = "", desc: String = "", b: [Int], click: Bool = false) -> JSONValue {
            .object(["parent": .number(Double(parent)), "depth": .number(Double(depth)), "cls": .string(cls), "resId": .string("a:id/x"), "text": .string(text), "desc": .string(desc), "pkg": .string("p"), "bounds": .array(b.map { .number(Double($0)) }), "clickable": .bool(click), "focusable": .bool(false)])
        }
        let nodes: JSONValue = .array([
            node(-1, 0, "android.widget.FrameLayout", b: [0, 0, 1000, 2000]),
            node(0, 1, "android.widget.Button", b: [0, 0, 40, 40], click: true),
            node(0, 1, "android.view.ViewGroup", b: [0, 100, 600, 400], click: true),
            node(2, 2, "android.widget.TextView", text: "Hi", b: [0, 100, 300, 200]),
            node(0, 1, "android.widget.ImageButton", desc: "Back", b: [0, 500, 400, 900], click: true),
        ])
        let dump = ok(["nodes": nodes, "rotation": .number(0), "density": .number(320)])
        let png = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=="
        let (h, fake) = hub(["ccm:dev-uidump": dump, "ccm:dev-screencap": ok(["png": .string(png), "width": .number(1), "height": .number(1)])])
        let m = DeviceUiTreeModel(id: "abc", hub: h)
        await m.load()
        let d = m.state.value
        XCTAssertEqual(d?.nodes.count, 5)
        XCTAssertEqual(d?.issues[1], [.missingLabel, .smallTarget])
        XCTAssertNil(d?.issues[2])
        XCTAssertNil(d?.issues[4])
        XCTAssertNotNil(m.shot)
        m.onlyIssues = true
        XCTAssertEqual(m.visible.map(\.id), [1])
        m.onlyIssues = false
        m.query = "button"
        XCTAssertEqual(m.visible.map(\.id), [1, 4])
        XCTAssertEqual(fake.called("ccm:dev-uidump"), 1)
        fake.set("ccm:dev-screencap", err("secure"))
        await m.load()
        XCTAssertNil(m.shot)
        XCTAssertNotNil(m.state.value)
        fake.set("ccm:dev-uidump", err("dump-failed"))
        await m.load()
        XCTAssertNotNil(m.state.error)
    }

    func testInsertPathNeverSubmitsAndWritesFile() async throws {
        let png = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=="
        let (h, _) = hub(["ccm:dev-screencap": ok(["png": .string(png), "width": .number(1), "height": .number(1)])])
        let rec = RecordingPaneInput()
        let base = FileManager.default.temporaryDirectory.appendingPathComponent("b12-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: base) }
        let target = AgentTarget(id: "tab:1", title: "claude", target: .tab("1"))
        let paste = DeviceAgentPaste(targets: { [target] }, input: rec)
        let m = DeviceCaptureModel(id: "abc", hub: h, paste: paste, shotBase: base)
        XCTAssertEqual(m.targets, [target])
        await m.insertPath(into: target, device: "Pixel 7")
        XCTAssertNil(m.insert)
        await m.load()
        await m.insertPath(into: target, device: "Pixel 7")
        XCTAssertEqual(m.insert?.error, false)
        let sent = await rec.sent
        XCTAssertEqual(sent.count, 1)
        let text = sent[0].1
        XCTAssertFalse(text.contains("\n"))
        XCTAssertFalse(text.contains("\r"))
        let path = text.trimmingCharacters(in: .whitespaces)
        XCTAssertTrue(path.hasPrefix(base.path))
        XCTAssertTrue(FileManager.default.fileExists(atPath: path))
        let none = DeviceCaptureModel(id: "abc", hub: h, paste: DeviceAgentPaste(targets: { [] }, input: RecordingPaneInput(result: .unavailable)), shotBase: base)
        await none.load()
        await none.insertPath(into: target, device: "x")
        XCTAssertEqual(none.insert?.error, true)
    }

    func testShotStorePrunesOld() throws {
        let base = FileManager.default.temporaryDirectory.appendingPathComponent("b12p-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: base) }
        let dir = ShotStore.directory(base)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let old = dir.appendingPathComponent("shot-old.png")
        try Data([1]).write(to: old)
        let later = Date().addingTimeInterval(ShotStore.keepSeconds + 60)
        XCTAssertNotNil(ShotStore.write(Data([2]), device: "a/b", base: base, now: later))
        XCTAssertFalse(FileManager.default.fileExists(atPath: old.path))
        XCTAssertTrue(ShotStore.fileName(device: "Pixel 7/x", at: later).hasSuffix("-Pixel-7-x.png"))
    }

    func testUiTestDensityAndLocale() async {
        let state: JSONValue = .object([
            "sdk": .number(34), "fontScale": .number(1), "density": .object(["physical": .number(420), "override": .null]),
            "animationsOff": .bool(false), "locale": .object(["supported": .bool(true), "current": .string("en")]), "changed": .array([]),
        ])
        let (h, fake) = hub(["ccm:dev-ui-read": ok(["state": state]), "ccm:dev-ui-set": ok(["state": state])])
        let m = DeviceUiTestModel(id: "abc", hub: h, defaults: suite())
        m.pkg = "com.ex.app"
        await m.load()
        m.densityText = "10"
        XCTAssertNil(m.densityValue)
        await m.applyDensity()
        XCTAssertEqual(fake.called("ccm:dev-ui-set"), 0)
        m.densityText = "320"
        await m.applyDensity()
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:dev-ui-set" }?.1[1], .object(["key": .string("density"), "value": .number(320)]))
        await m.resetDensity()
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:dev-ui-set" }?.1[1], .object(["key": .string("density"), "value": .null]))
        m.localeText = "vi-VN"
        XCTAssertTrue(m.canSetLocale)
        await m.applyLocale()
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:dev-ui-set" }?.1[1], .object(["key": .string("locale"), "pkg": .string("com.ex.app"), "value": .string("vi-VN")]))
        m.localeText = "not a tag"
        XCTAssertFalse(m.canSetLocale)
        XCTAssertTrue(UiInput.localeValid(""))
        XCTAssertFalse(UiInput.localeValid("e"))
    }

    func testPrefRuleMirrorsCore() {
        XCTAssertEqual(PrefRule.after(type: "int", text: " 07 "), .string("7"))
        XCTAssertNil(PrefRule.after(type: "int", text: "2147483648"))
        XCTAssertEqual(PrefRule.after(type: "long", text: "2147483648"), .string("2147483648"))
        XCTAssertNil(PrefRule.after(type: "long", text: "9223372036854775808"))
        XCTAssertNil(PrefRule.after(type: "float", text: "nan"))
        XCTAssertEqual(PrefRule.after(type: "float", text: "1.5"), .string("1.5"))
        XCTAssertNil(PrefRule.after(type: "boolean", text: "yes"))
        XCTAssertEqual(PrefRule.after(type: "set", text: "a\nb"), .array([.string("a"), .string("b")]))
        XCTAssertEqual(PrefRule.after(type: "set", text: ""), .array([]))
        XCTAssertEqual(PrefRule.after(type: "string", text: " keep "), .string(" keep "))
        XCTAssertNil(PrefRule.after(type: "other", text: "x"))
    }

    private func prefsModel(_ extra: [String: JSONValue] = [:]) async -> (DeviceAppDataModel, FakeChannels) {
        let list = ok(["pkg": .string("com.ex"), "databases": .array([]), "prefs": .array([.object(["name": .string("p.xml"), "size": .null])]), "skipped": .number(0)])
        let prefs = ok(["name": .string("p.xml"), "hasOriginal": .bool(true), "entries": .array([
            .object(["key": .string("count"), "type": .string("int"), "value": .string("3")]),
            .object(["key": .string("auth_token"), "type": .string("string"), "value": .string("abc")]),
        ])])
        var replies: [String: JSONValue] = ["ccm:appdata-list": list, "ccm:appdata-prefs-read": prefs]
        for (k, v) in extra { replies[k] = v }
        let (h, fake) = hub(replies)
        let m = DeviceAppDataModel(id: "abc", hub: h, defaults: suite())
        m.pkg = "com.ex"
        await m.load()
        await m.openPrefs("p.xml")
        return (m, fake)
    }

    func testPrefsEditNeedsConfirmAndBlocksSensitive() async {
        let after = ok(["name": .string("p.xml"), "hasOriginal": .bool(true), "entries": .array([.object(["key": .string("count"), "type": .string("int"), "value": .string("9")])])])
        let (m, fake) = await prefsModel(["ccm:appdata-prefs-write": after])
        guard case .prefs(let entries, let has)? = m.detail.value?.kind else { return XCTFail("kind") }
        XCTAssertTrue(has)
        m.beginEdit(entries[1])
        XCTAssertNil(m.editing)
        m.beginEdit(entries[0])
        XCTAssertEqual(m.editing, "count")
        XCTAssertFalse(m.editChanged)
        m.edit.text = "x"
        XCTAssertNil(m.editAfter)
        m.requestWrite()
        XCTAssertFalse(m.edit.pendingWrite)
        m.edit.text = "9"
        m.requestWrite()
        XCTAssertTrue(m.edit.pendingWrite)
        XCTAssertEqual(fake.called("ccm:appdata-prefs-write"), 0)
        await m.confirmWrite()
        let call = fake.calls.last { $0.0 == "ccm:appdata-prefs-write" }?.1
        XCTAssertEqual(call?[0], .string("abc"))
        XCTAssertEqual(call?[1], .string("com.ex"))
        XCTAssertEqual(call?[2], .string("p.xml"))
        XCTAssertEqual(call?[3], .object(["key": .string("count"), "type": .string("int"), "before": .string("3"), "after": .string("9")]))
        XCTAssertNil(m.editing)
        XCTAssertEqual(m.actionNote?.error, false)
        guard case .prefs(let now, _)? = m.detail.value?.kind else { return XCTFail("kind") }
        XCTAssertEqual(now.first?.value, "9")
    }

    func testPrefsWriteCancelledByCoreAndRestoreAndClear() async {
        let (m, fake) = await prefsModel(["ccm:appdata-prefs-write": err("cancelled"), "ccm:appdata-prefs-restore": err("no-original"), "ccm:dev-clear-data": ok([:])])
        guard case .prefs(let entries, _)? = m.detail.value?.kind else { return XCTFail("kind") }
        m.beginEdit(entries[0])
        m.edit.text = "5"
        m.requestWrite()
        await m.confirmWrite()
        XCTAssertNil(m.actionNote)
        XCTAssertEqual(m.editing, "count")
        m.requestRestore()
        XCTAssertTrue(m.edit.pendingRestore)
        await m.confirmRestore()
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:appdata-prefs-restore" }?.1, [.string("abc"), .string("com.ex"), .string("p.xml")])
        XCTAssertEqual(m.actionNote?.error, true)
        m.pendingClear = true
        await m.confirmClear()
        XCTAssertFalse(m.pendingClear)
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:dev-clear-data" }?.1, [.string("abc"), .string("com.ex")])
        XCTAssertEqual(fake.called("ccm:appdata-list"), 2)
        XCTAssertEqual(m.actionNote?.error, false)
    }

    func testDbRowsQueryAndPaging() async {
        let list = ok(["pkg": .string("com.ex"), "databases": .array([.object(["name": .string("a.db"), "size": .number(1), "wal": .bool(false)])]), "prefs": .array([]), "skipped": .number(0)])
        let open = ok(["handle": .string("h1"), "name": .string("a.db"), "size": .number(1), "tables": .array([.object(["name": .string("t"), "type": .string("table"), "rows": .number(450)])]), "walFrames": .number(0)])
        let rows = ok(["columns": .array([.string("id"), .string("password"), .string("blob")]), "rows": .array([.array([.number(1), .string("secret"), .object(["blob": .number(12)])]), .array([.number(2.5), .null, .string("x")])]), "total": .number(450), "truncated": .bool(false)])
        let (h, fake) = hub(["ccm:appdata-list": list, "ccm:appdata-db-open": open, "ccm:appdata-db-rows": rows, "ccm:appdata-db-query": rows, "ccm:appdata-db-close": .bool(true)])
        let m = DeviceAppDataModel(id: "abc", hub: h, defaults: suite())
        m.pkg = "com.ex"
        await m.load()
        await m.openDb("a.db")
        XCTAssertEqual(m.dbHandle, "h1")
        await m.openTable("t")
        let r = m.dbView.rows.value
        XCTAssertEqual(r?.columns, ["id", "password", "blob"])
        XCTAssertEqual(r?.rows[0], [.number("1"), .text("secret"), .blob(12)])
        XCTAssertEqual(r?.rows[1][0], .number("2.5"))
        XCTAssertTrue(DbRules.isSensitive(column: "password"))
        XCTAssertEqual(DbRules.lastPage(total: 450), 2)
        await m.turnPage(-1)
        XCTAssertEqual(m.dbView.page, 0)
        await m.turnPage(1)
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:appdata-db-rows" }?.1, [.string("h1"), .string("t"), .number(1)])
        await m.turnPage(1)
        await m.turnPage(1)
        XCTAssertEqual(m.dbView.page, 2)
        m.showQuery()
        m.dbView.sql = "  SELECT 1  "
        await m.runQuery()
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:appdata-db-query" }?.1, [.string("h1"), .string("SELECT 1")])
        fake.set("ccm:appdata-db-query", err("sql-rejected", "write"))
        await m.runQuery()
        if case .failed(let t) = m.dbView.rows { XCTAssertTrue(t.contains("write")) } else { XCTFail("rows") }
        await m.end()
        XCTAssertEqual(fake.called("ccm:appdata-db-close"), 1)
    }

    private func filesModel(_ extra: [String: JSONValue] = [:]) async -> (DeviceFilesModel, FakeChannels) {
        let list = ok(["path": .string("/sdcard"), "entries": .array([
            .object(["name": .string("a.txt"), "kind": .string("file"), "size": .number(10), "modified": .null]),
            .object(["name": .string("d"), "kind": .string("dir"), "size": .null, "modified": .null]),
        ]), "skipped": .number(0)])
        var replies: [String: JSONValue] = ["ccm:devfs-list": list]
        for (k, v) in extra { replies[k] = v }
        let (h, fake) = hub(replies)
        let m = DeviceFilesModel(id: "abc", hub: h, defaults: suite())
        await m.load()
        return (m, fake)
    }

    func testFilesPullAndPushUseListedScope() async {
        let (m, fake) = await filesModel([
            "ccm:devfs-pull": ok(["local": .string("/Users/x/Downloads/a.txt"), "name": .string("a.txt"), "inDir": .string("/Users/x/Downloads")]),
            "ccm:devfs-push": ok(["pushed": .array([.string("f")]), "skipped": .array([])]),
            "ccm:devfs-open": .bool(true),
        ])
        let entry = m.state.value!.entries.first { $0.name == "a.txt" }!
        await m.pull(entry)
        let req = fake.calls.last { $0.0 == "ccm:devfs-pull" }?.1[1]
        XCTAssertEqual(req?["scope"], .object(["kind": .string("sdcard")]))
        XCTAssertEqual(req?["path"], .string("/sdcard/a.txt"))
        XCTAssertEqual(req?["kind"], .string("file"))
        XCTAssertEqual(req?["dest"], .object(["kind": .string("pick")]))
        XCTAssertEqual(req?["transfer"]?.string?.count, 16)
        XCTAssertEqual(m.pulledLocal, "/Users/x/Downloads/a.txt")
        XCTAssertEqual(m.transferNote?.error, false)
        XCTAssertNil(m.transfer)
        await m.reveal()
        XCTAssertEqual(fake.calls.last?.1, [.string("/Users/x/Downloads/a.txt"), .string("reveal")])
        await m.pickPush()
        let push = fake.calls.last { $0.0 == "ccm:devfs-push" }?.1[1]
        XCTAssertEqual(push?["dir"], .string("/sdcard"))
        XCTAssertEqual(push?["source"], .object(["kind": .string("pick")]))
        XCTAssertEqual(fake.called("ccm:devfs-list"), 2)
        XCTAssertEqual(m.transferNote?.error, false)
    }

    func testFilesDropNeedsConfirmAndLimit() async {
        let (m, fake) = await filesModel(["ccm:devfs-push": ok(["pushed": .array([.string("f")]), "skipped": .array([.string("g")])])])
        m.requestDrop(["/tmp/a", "/tmp/b"])
        XCTAssertEqual(m.pendingDrop, ["/tmp/a", "/tmp/b"])
        XCTAssertEqual(fake.called("ccm:devfs-push"), 0)
        await m.confirmDrop()
        XCTAssertNil(m.pendingDrop)
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:devfs-push" }?.1[1]["source"], .object(["kind": .string("paths"), "paths": .array([.string("/tmp/a"), .string("/tmp/b")])]))
        m.requestDrop((0..<21).map { "/tmp/\($0)" })
        XCTAssertNil(m.pendingDrop)
        XCTAssertEqual(m.transferNote?.error, true)
        XCTAssertEqual(TransferRules.dropPaths([URL(fileURLWithPath: "/tmp/z"), URL(string: "https://x.y/z")!]), ["/tmp/z"])
    }

    func testTransferProgressAndCancel() async {
        let (m, fake) = await filesModel(["ccm:devfs-cancel": .bool(true)])
        m.transfer = TransferProgress(transfer: "0123456789abcdef", name: "a", push: false, total: 100)
        m.handle(ChannelEvent(name: "ccm:devfs-progress", payload: .object(["transfer": .string("ffffffffffffffff"), "done": .number(5)])))
        XCTAssertEqual(m.transfer?.done, 0)
        m.handle(ChannelEvent(name: "ccm:devfs-progress", payload: .object(["transfer": .string("0123456789abcdef"), "name": .string("a"), "done": .number(50), "total": .number(100), "index": .number(0), "count": .number(1)])))
        XCTAssertEqual(m.transfer?.fraction, 0.5)
        await m.cancelTransfer()
        XCTAssertEqual(fake.calls.last?.1, [.string("0123456789abcdef")])
        let (m2, _) = await filesModel(["ccm:devfs-pull": .object(["ok": .bool(false), "error": .string("cancelled")])])
        await m2.pull(m2.state.value!.entries.first { $0.name == "a.txt" }!)
        XCTAssertEqual(m2.transferNote?.error, false)
        XCTAssertNil(m2.transfer)
    }

    func testAppPullDirUnsupported() async {
        let (m, _) = await filesModel()
        m.scope = .app
        m.listed = FsListed(scope: .app, pkg: "com.ex", path: "/")
        XCTAssertFalse(m.canPull(FsEntry(name: "d", kind: "dir")))
        XCTAssertTrue(m.canPull(FsEntry(name: "f", kind: "file")))
    }
}
