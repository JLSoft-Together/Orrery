import XCTest
import OrreryBridge
@testable import FeatureRun

final class HoldChannels: Channels, @unchecked Sendable {
    private let lock = NSLock()
    private var held: [CheckedContinuation<Result<JSONValue, ChannelError>, Never>] = []
    private var holding: Set<String> = []
    let fake: FakeChannels
    let arrived: AsyncStream<Void>
    private let signal: AsyncStream<Void>.Continuation

    init(_ fake: FakeChannels) {
        self.fake = fake
        (arrived, signal) = AsyncStream.makeStream()
    }

    func hold(_ channel: String) { lock.withLock { _ = holding.insert(channel) } }

    func waitForCall() async {
        var it = arrived.makeAsyncIterator()
        _ = await it.next()
    }

    func release(_ reply: JSONValue) {
        let all = lock.withLock {
            let h = held
            held = []
            holding = []
            return h
        }
        for c in all { c.resume(returning: .success(reply)) }
    }

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        if lock.withLock({ holding.contains(channel) }) {
            return await withCheckedContinuation { c in
                lock.withLock { held.append(c) }
                signal.yield()
            }
        }
        return await fake.call(channel, args)
    }
}

func m5JSON(_ s: String) -> JSONValue {
    (try? JSONDecoder().decode(JSONValue.self, from: Data(s.utf8))) ?? .null
}

@MainActor
final class RunConfigM5Tests: XCTestCase {
    static let secret = "s3cret-value-9"
    static let configs = m5JSON(#"[{"id":"c1","name":"main","type":"custom","cwd":"/r","shared":false,"env":{"API_KEY":"s3cret-value-9"},"beforeLaunch":[],"command":"run"}]"#)

    private func make(_ extra: [String: JSONValue] = [:]) async -> (RunConfigEditor, FakeChannels) {
        let fake = FakeChannels(["ccm:run-configs": Self.configs].merging(extra) { $1 })
        let m = RunConfigEditor(hub: ChannelHub(channels: fake), root: "/r")
        await m.load()
        return (m, fake)
    }

    func testExternalEditIsNotOverwritten() async {
        let (m, fake) = await make()
        m.set("command", "mine")
        fake.set("ccm:run-configs", m5JSON(#"[{"id":"c1","name":"main","type":"custom","cwd":"/r","shared":false,"env":{},"beforeLaunch":[],"command":"theirs"}]"#))
        await m.save()
        XCTAssertEqual(fake.called("ccm:run-config-save"), 0)
        XCTAssertTrue(m.conflict)
        XCTAssertFalse(m.canSave)
        XCTAssertEqual(m.draft?["command"], "mine")
        m.reload()
        XCTAssertEqual(m.pending, .reload)
        await m.confirmPending()
        XCTAssertEqual(m.draft?["command"], "theirs")
        XCTAssertFalse(m.conflict)
    }

    func testRemovedOutsideAndUnreadableDoNotWrite() async {
        let (m, fake) = await make()
        m.set("name", "renamed")
        fake.set("ccm:run-configs", .array([]))
        await m.save()
        XCTAssertTrue(m.conflict)
        let (n, other) = await make()
        n.set("name", "renamed")
        other.fail("ccm:run-configs", .failed("disk"))
        await n.save()
        XCTAssertEqual(n.error, "disk")
        XCTAssertEqual(fake.called("ccm:run-config-save") + other.called("ccm:run-config-save"), 0)
    }

    func testSaveSendsTrimmedDraftAndKeepsEnv() async {
        let saved = m5JSON(#"{"id":"c1","name":"main","type":"custom","cwd":"/r","shared":false,"env":{"API_KEY":"s3cret-value-9"},"beforeLaunch":[],"command":"next"}"#)
        let (m, fake) = await make(["ccm:run-config-save": saved])
        m.set("command", "  next ")
        await m.save()
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:run-config-save" }?.1.last, saved)
        XCTAssertFalse(m.dirty)
        XCTAssertNil(m.error)
    }

    func testRejectedAndInvalidAreReported() async {
        let (m, fake) = await make(["ccm:run-config-save": .null])
        m.set("command", "")
        await m.save()
        XCTAssertEqual(fake.called("ccm:run-config-save"), 0)
        XCTAssertNotNil(m.error)
        m.set("command", "x")
        await m.save()
        XCTAssertEqual(fake.called("ccm:run-config-save"), 1)
        XCTAssertNotNil(m.error)
        XCTAssertTrue(m.dirty)
    }

    func testDeleteNeedsOneConfirm() async {
        let (m, fake) = await make(["ccm:run-config-delete": .bool(true)])
        m.requestDelete()
        XCTAssertEqual(fake.called("ccm:run-config-delete"), 0)
        await m.confirmPending()
        await m.confirmPending()
        XCTAssertEqual(fake.called("ccm:run-config-delete"), 1)
    }

    func testNewConfigSavesWithoutId() async {
        let (m, fake) = await make(["ccm:run-config-save": m5JSON(#"{"id":"n1","name":"a","type":"custom","cwd":"/r","command":"ls"}"#)])
        m.create(.custom)
        m.set("command", "ls")
        await m.save()
        let sent = fake.calls.last { $0.0 == "ccm:run-config-save" }?.1.last
        XCTAssertNil(sent?["id"])
        XCTAssertEqual(sent?["cwd"]?.string, "/r")
        XCTAssertEqual(m.draft?.id, "n1")
    }

    func testEnvEditKeepsValueWhenEmptyAndMasks() async {
        let (m, _) = await make()
        guard let d = m.draft else { return XCTFail("draft") }
        XCTAssertEqual(d.envShown("API_KEY", revealed: false), SecretMask.hidden)
        for text in ["\(d)", String(reflecting: d), d.summary, String(describing: m.configs)] {
            XCTAssertFalse(text.contains(Self.secret), text)
        }
        var dumped = ""
        dump(d, to: &dumped)
        XCTAssertFalse(dumped.contains(Self.secret))
        m.editEnv("API_KEY")
        XCTAssertEqual(m.envValue, "")
        m.applyEnv()
        XCTAssertEqual(m.draft?.envValue("API_KEY"), Self.secret)
        XCTAssertFalse(m.dirty)
        m.envKey = "1bad"
        m.applyEnv()
        XCTAssertNotNil(m.error)
    }

    func testImportScansMasksAndImportsOnlyPicked() async {
        let fake = FakeChannels(["ccm:run-configs": Self.configs])
        let found = m5JSON(#"[{"id":"imp-1","name":"main","type":"custom","cwd":"/r","command":"API_KEY=qwerty ./go --token tk-987 --dart-define=A=abc123","env":{"STRIPE":"sk_live_zzz"}}]"#)
        fake.set("ccm:run-config-import", found)
        let m = RunImportModel(hub: ChannelHub(channels: fake), root: "/r")
        await m.scan()
        let text = m.items.value?.first?.draft.summary ?? ""
        for leak in ["qwerty", "tk-987", "abc123", "sk_live_zzz"] { XCTAssertFalse(text.contains(leak), leak) }
        XCTAssertEqual(m.items.value?.first?.clash, true)
        await m.importPicked()
        XCTAssertEqual(fake.called("ccm:run-config-import"), 1)
        m.toggle("imp-1")
        await m.importPicked()
        XCTAssertEqual(fake.calls.filter { $0.0 == "ccm:run-config-import" }.map { $0.1.last }[1], .array([.string("imp-1")]))
    }
}

@MainActor
final class RunBuildM5Tests: XCTestCase {
    static func plan(green: Bool) -> JSONValue {
        m5JSON(#"{"ok":true,"apps":[{"dir":"/r","name":"Demo","version":"1.0","variants":["release"],"green":\#(green),"rows":[{"id":"keystore","status":"\#(green ? "ok" : "fail")","detail":"d"}]}]}"#)
    }

    private func release(green: Bool) async -> (ReleaseBuildModel, FakeChannels) {
        let fake = FakeChannels(["ccm:release-build-plan": Self.plan(green: green), "ccm:release-board": m5JSON(#"{"ok":true,"apps":[]}"#), "ccm:release-build-start": m5JSON(#"{"ok":true,"sessionId":"s9"}"#)])
        let m = ReleaseBuildModel(hub: ChannelHub(channels: fake), root: "/r")
        await m.load()
        return (m, fake)
    }

    func testRedPreflightCannotBuild() async {
        let (m, fake) = await release(green: false)
        XCTAssertFalse(m.canBuild)
        m.request("apk")
        XCTAssertNil(m.pending)
        m.pending = "apk"
        await m.confirm()
        XCTAssertEqual(fake.called("ccm:release-build-start"), 0)
        XCTAssertNotNil(m.error)
    }

    func testGreenBuildsOnlyAfterConfirmAndFollowsSession() async {
        let (m, fake) = await release(green: true)
        m.request("aab")
        XCTAssertEqual(fake.called("ccm:release-build-start"), 0)
        await m.confirm()
        XCTAssertEqual(fake.called("ccm:release-build-start"), 1)
        XCTAssertEqual(m.sessionId, "s9")
        XCTAssertFalse(m.canBuild)
        m.apply(.log(sessionId: "s9", lines: [RunLogLine(text: "> Task :app")]))
        XCTAssertEqual(m.lastLine, "> Task :app")
        m.apply(.session(RunSession(id: "s9", state: "failed", failure: EnvIssue(code: "gradle"))))
        XCTAssertNil(m.sessionId)
        XCTAssertEqual(m.error, "gradle")
    }

    func testBuildThatEndsBeforeStartReturnsIsNotStuck() async {
        let (m, _) = await release(green: true)
        m.apply(.session(RunSession(id: "s9", state: "failed", failure: EnvIssue(code: "gradle"))))
        m.request("apk")
        await m.confirm()
        XCTAssertNil(m.sessionId)
        XCTAssertEqual(m.error, "gradle")
    }

    func testCorePreflightRefusalKeepsItOff() async {
        let (m, fake) = await release(green: true)
        fake.set("ccm:release-build-start", m5JSON(#"{"ok":false,"error":"preflight"}"#))
        fake.set("ccm:release-build-plan", Self.plan(green: false))
        m.request("apk")
        await m.confirm()
        XCTAssertFalse(m.canBuild)
        XCTAssertNotNil(m.error)
    }

    func testLateCheckReplyIsDropped() async {
        let fake = FakeChannels(["ccm:build-pick": .string("/r/a.apk")])
        let held = HoldChannels(fake)
        let m = BuildCheckModel(hub: ChannelHub(channels: held), root: "/r")
        held.hold("ccm:build-check")
        let first = Task { await m.pick() }
        await held.waitForCall()
        fake.set("ccm:build-history", m5JSON(#"{"ok":true,"machine":"m","entries":[{"id":"e1","name":"a","status":"ok"}]}"#))
        await m.show(.history)
        held.release(m5JSON(#"{"ok":true,"entry":{"id":"late"}}"#))
        await first.value
        XCTAssertEqual(m.checked, .null)
        XCTAssertEqual(m.history.value?.count, 1)
    }

    func testProjectSwitchDropsSheetAndLateConfigs() async {
        var replies = RunFixtures.replies
        replies["ccm:run-configs"] = .array([])
        let fake = FakeChannels(replies)
        let held = HoldChannels(fake)
        let run = RunModel(hub: ChannelHub(channels: held))
        run.cwd = "/r"
        await run.loading?.value
        held.hold("ccm:release-build-plan")
        run.open(.release)
        await held.waitForCall()
        let old = run.sheetTask
        run.cwd = "/other"
        await run.loading?.value
        held.release(Self.plan(green: true))
        await old?.value
        XCTAssertNil(run.sheet)
        run.open(.release)
        await run.sheetTask?.value
        guard case .release(let m)? = run.sheet else { return XCTFail("sheet") }
        XCTAssertEqual(m.root, "/other")
    }

    func testBuildSkipAndCompare() async {
        let fake = FakeChannels([
            "ccm:build-pick": .string("/r/a.apk"),
            "ccm:build-check": m5JSON(#"{"ok":true,"blocked":true,"skipped":false,"entry":{"id":"e1","name":"a.apk","status":"fail","checks":[{"id":"debuggable","status":"fail","reason":"debuggable"}]}}"#),
            "ccm:build-skip": m5JSON(#"{"ok":true,"skipped":true,"id":"e1"}"#),
            "ccm:build-compare": m5JSON(#"{"ok":true,"before":{"name":"a"},"after":{"name":"b"},"rows":[{"id":"fileSize","unit":"bytes","before":1024,"after":2048,"trend":"worse"}]}"#),
        ])
        let m = BuildCheckModel(hub: ChannelHub(channels: fake), root: "/r")
        await m.pick()
        XCTAssertEqual(BuildFormat.checkRows(m.checked).count, 2)
        XCTAssertTrue(m.canSkip)
        await m.skip()
        XCTAssertFalse(m.canSkip)
        m.toggle("e1")
        m.toggle("e2")
        await m.compare()
        XCTAssertEqual(BuildFormat.buildCompareRows(m.compared).last?.detail, "1.0 KB > 2.0 KB (+1.0 KB)")
    }

    func testApkCompareErrorIsShown() async {
        let fake = FakeChannels(["ccm:apk-pick": .string("/r/a.apk"), "ccm:apk-compare": m5JSON(#"{"ok":false,"error":"not-zip"}"#)])
        let m = ApkCompareModel(hub: ChannelHub(channels: fake))
        await m.pick(.older)
        await m.pick(.newer)
        XCTAssertNotNil(m.error)
        XCTAssertFalse(m.working)
        XCTAssertTrue(m.rows.isEmpty)
    }

    func testProblemsFollowRunsAndRoot() {
        var p = RunProblems()
        let err = BuildError(m5JSON(#"{"file":"app/A.kt","line":4,"col":2,"message":"bad","severity":"error"}"#))
        p.apply(.session(RunSession(id: "s1", configId: "c", cwd: "/r", startedAt: 1)))
        p.apply(.error(sessionId: "s1", error: err))
        p.apply(.error(sessionId: "s1", error: err))
        XCTAssertEqual(p.items(under: "/r").map { "\($0.file):\($0.line)" }, ["/r/app/A.kt:4"])
        XCTAssertTrue(p.items(under: "/rr").isEmpty)
        p.apply(.session(RunSession(id: "s2", configId: "c", cwd: "/r", startedAt: 2)))
        XCTAssertTrue(p.items(under: "/r").isEmpty)
        p.apply(.error(sessionId: "s2", error: err))
        p.clear(under: "/r")
        XCTAssertTrue(p.items(under: "/r").isEmpty)
    }

    func testEmulatorLaunchFailureIsShown() async {
        let fake = FakeChannels(["ccm:run-emulators": m5JSON(#"[{"id":"p","name":"Pixel","source":"adb"}]"#), "ccm:run-launch-emulator": m5JSON(#"{"ok":false,"error":{"code":"no-emulator"}}"#)])
        let m = EmulatorModel(hub: ChannelHub(channels: fake))
        await m.load()
        guard let item = m.items.value?.first else { return XCTFail("items") }
        await m.launch(item)
        XCTAssertEqual(m.error, "no-emulator")
    }
}

@MainActor
final class DeviceInstallTests: XCTestCase {
    private func make(_ extra: [String: JSONValue] = [:]) async -> (DevicesModel, FakeChannels) {
        let replies = RunFixtures.replies.merging([
            "ccm:apk-pick": .string("/tmp/app.apk"),
            "ccm:apk-analyze": m5JSON(#"{"ok":true,"report":{"fileSize":10,"manifest":{"pkg":"a.b","versionName":"1"}}}"#),
            "ccm:dev-install": m5JSON(#"{"ok":false,"error":"signature"}"#),
        ].merging(extra) { $1 }) { $1 }
        let fake = FakeChannels(replies)
        let m = DevicesModel(hub: ChannelHub(channels: fake))
        await m.reload()
        m.toggleAll()
        return (m, fake)
    }

    func testInstallWaitsForConfirmAndShowsErrors() async {
        let (m, fake) = await make()
        await m.startInstall()
        XCTAssertEqual(m.install?.phase, .confirm)
        XCTAssertEqual(fake.called("ccm:dev-install"), 0)
        await m.confirmInstall()
        XCTAssertEqual(m.install?.phase, .done)
        XCTAssertEqual(m.install?.failed, m.install?.targets.count)
        XCTAssertFalse(m.install?.results.first?.error?.isEmpty ?? true)
        XCTAssertEqual(fake.called("ccm:dev-clear-data"), 0)
    }

    func testBadFileCannotInstall() async {
        let (m, fake) = await make(["ccm:apk-analyze": m5JSON(#"{"ok":false,"error":"not-zip"}"#)])
        await m.startInstall()
        XCTAssertNotNil(m.install?.problem)
        await m.confirmInstall()
        XCTAssertEqual(fake.called("ccm:dev-install"), 0)
    }

    func testCancelledPickLeavesNothing() async {
        let (m, _) = await make(["ccm:apk-pick": .null])
        await m.startInstall()
        XCTAssertNil(m.install)
    }
}
