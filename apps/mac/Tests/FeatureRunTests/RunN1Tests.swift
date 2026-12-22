import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureRun

@MainActor
final class RunToolsN1Tests: XCTestCase {
    private func hub(_ fake: FakeChannels) -> ChannelHub { ChannelHub(channels: fake) }

    static let settings = m5JSON(#"{"flutterSdk":"/f","androidSdk":null,"jdk":null,"flutterSdkProjects":{"/r":"/fx"}}"#)
    static let report = m5JSON(#"{"checks":[{"name":"JDK","status":"ok","summary":"17","messages":[]},{"name":"SDK","status":"error","summary":"","messages":[{"status":"error","text":"missing"}]}]}"#)

    func testToolchainLoadsAndSetsSdkOnlyAfterConfirm() async {
        let fake = FakeChannels(["ccm:run-settings": Self.settings, "ccm:run-toolchain": Self.report, "ccm:run-project-sdk-set": .null])
        let m = ToolchainModel(hub: hub(fake), root: "/r", kind: "zzz")
        await m.load()
        XCTAssertEqual(m.kind, "flutter")
        XCTAssertEqual(m.badCount, 1)
        XCTAssertTrue(m.canClear)
        m.path = "rel/path"
        XCTAssertFalse(m.canSet)
        m.requestSet()
        XCTAssertNil(m.confirmSet)
        XCTAssertNotNil(m.error)
        m.path = "/sdk"
        m.requestSet()
        XCTAssertEqual(fake.called("ccm:run-project-sdk-set"), 0)
        await m.confirm()
        XCTAssertEqual(fake.called("ccm:run-project-sdk-set"), 1)
        XCTAssertEqual(m.error, L.s("run.tc.refused"))
    }

    func testToolchainDropsLateReportAndShowsFailures() async {
        let fake = FakeChannels(["ccm:run-settings": Self.settings, "ccm:run-toolchain": Self.report])
        let hold = HoldChannels(fake)
        hold.hold("ccm:run-toolchain")
        let m = ToolchainModel(hub: ChannelHub(channels: hold), root: "/r", kind: "flutter")
        let first = Task { await m.load() }
        await hold.waitForCall()
        fake.fail("ccm:run-settings", .offline)
        await m.load()
        XCTAssertEqual(m.checks.error, .offline)
        hold.release(Self.report)
        await first.value
        XCTAssertEqual(m.checks.error, .offline)
    }

    func testScriptsPasteRefusesMultiLineAndJoinsPaths() async {
        let fake = FakeChannels(["ccm:scripts": m5JSON(#"{"groups":[{"source":"npm","file":"package.json","items":[{"name":"build","run":"npm run build"},{"name":"two","run":"a\nb"},{"bad":1}]}]}"#)])
        let m = ScriptsModel(hub: hub(fake), root: "/r/")
        await m.load()
        XCTAssertEqual(m.total, 2)
        let items = m.groups.value?.first?.items ?? []
        var sent: [String] = []
        m.paste(items[1]) { sent.append($0) }
        XCTAssertEqual(sent, [])
        XCTAssertNotNil(m.note)
        m.paste(items[0]) { sent.append($0) }
        XCTAssertEqual(sent, ["npm run build"])
        XCTAssertEqual(m.openPath(items[0]), "/r/package.json")
    }

    static let env = m5JSON(#"{"ok":true,"template":{"name":".env.example"},"files":[{"name":".env","rows":[{"key":"API_KEY","status":"ok","line":1},{"key":"NEW","status":"missing"},{"key":"E","status":"empty"}]},{"name":".env.local","rows":[],"error":"too-large"}]}"#)

    func testEnvValuesStayMaskedUntilRevealedAndAreForgotten() async {
        let fake = FakeChannels(["ccm:env-check": Self.env, "ccm:env-reveal": m5JSON(#"{"ok":true,"value":"s3cret-value-9"}"#)])
        let m = EnvModel(hub: hub(fake), root: "/r")
        await m.load()
        let rows = m.files.value?.first?.rows ?? []
        XCTAssertEqual(m.display(rows[0]), EnvModel.mask)
        XCTAssertEqual(m.count("missing"), 1)
        XCTAssertEqual(m.prompt?.contains("NEW (.env)"), true)
        await m.reveal(rows[1])
        XCTAssertEqual(fake.called("ccm:env-reveal"), 0)
        await m.reveal(rows[0])
        XCTAssertEqual(m.display(rows[0]), "s3cret-value-9")
        XCTAssertFalse("\(Mirror(reflecting: m).children.map { "\($0.value)" })".contains("s3cret"))
        XCTAssertEqual(m.prompt?.contains("s3cret"), false)
        m.forget()
        XCTAssertEqual(m.display(rows[0]), EnvModel.mask)
    }

    func testEnvLateRevealIsDroppedAfterTheSheetCloses() async {
        let fake = FakeChannels(RunFixtures.replies.merging(["ccm:env-check": Self.env]) { $1 })
        let hold = HoldChannels(fake)
        let model = RunModel(hub: ChannelHub(channels: hold))
        model.cwd = "/r"
        await model.loading?.value
        model.open(.env)
        await model.sheetTask?.value
        guard case .env(let m) = model.sheet, let row = m.files.value?.first?.rows.first else { return XCTFail("no env sheet") }
        hold.hold("ccm:env-reveal")
        let task = Task { await m.reveal(row) }
        await hold.waitForCall()
        model.closeSheet()
        hold.release(m5JSON(#"{"ok":true,"value":"late"}"#))
        await task.value
        XCTAssertNil(m.value(row))
    }

    func testEnvAndI18nErrorsAreShown() async {
        let fake = FakeChannels(["ccm:env-check": m5JSON(#"{"ok":false,"error":"denied"}"#), "ccm:i18n-scan": m5JSON(#"{"ok":false,"error":"failed"}"#)])
        let e = EnvModel(hub: hub(fake), root: "/r")
        await e.load()
        XCTAssertNotNil(e.error)
        let i = I18nModel(hub: hub(fake), root: "/r")
        await i.load()
        XCTAssertNotNil(i.error)
        XCTAssertEqual(i.sets.value, [])
    }

    func testI18nCountsAndCapsThePromptKeys() async {
        let keys = (0..<60).map { #"{"key":"k\#($0)"}"# }.joined(separator: ",")
        let scan = #"{"ok":true,"truncated":true,"sets":[{"kind":"arb","dir":"lib/l10n","base":{"locale":"en","keys":75},"locales":[{"locale":"vi","files":["lib/l10n/vi.arb"],"counts":{"missing":75,"extra":0,"same":0},"missing":[\#(keys)]},{"locale":"fr","counts":{"missing":0,"extra":1,"same":0}},{"locale":"de","error":"invalid","counts":{}}]}]}"#
        let m = I18nModel(hub: hub(FakeChannels(["ccm:i18n-scan": m5JSON(scan)])), root: "/r")
        await m.load()
        XCTAssertTrue(m.truncated)
        let set = m.sets.value![0]
        XCTAssertEqual(set.locales.map(\.look), [.warn, .unknown, .fail])
        XCTAssertEqual(m.missingTotal, 75)
        let prompt = m.prompt(set, set.locales[0])
        XCTAssertTrue(prompt.contains("(+35)") && prompt.contains("k39") && !prompt.contains("k40"))
        XCTAssertEqual(m.openPath(set.locales[0]), "/r/lib/l10n/vi.arb")
        XCTAssertNil(m.openPath(set.locales[1]))
    }

    func testLibsOnlyCallsTheNetworkOnDemandAndReportsVulns() async {
        let fake = FakeChannels([
            "ccm:read-file": m5JSON(#"{"kind":"text","text":"dependencies:\n  http: ^1.0.0\n"}"#),
            "ccm:libs-check": m5JSON(#"{"ok":true,"results":[{"eco":"pub","name":"http","ok":true,"stable":"2.0.0","registry":"pub"}]}"#),
            "ccm:libs-vulns": m5JSON(#"{"ok":true,"results":[{"eco":"pub","name":"http","version":"1.0.0","ok":true,"vulns":[{"id":"G1","severity":"high","summary":"s"}]}]}"#),
        ])
        let m = LibsModel(hub: hub(fake), root: "/r", kind: "flutter")
        XCTAssertEqual(m.path, "/r/pubspec.yaml")
        XCTAssertEqual(fake.calls.count, 0)
        await m.check()
        XCTAssertEqual(m.rows.map(\.vulns), [1])
        XCTAssertEqual(m.outdated, 1)
        XCTAssertNotNil(m.rows.first?.page)
        XCTAssertEqual(m.prompt?.contains("SECURITY"), true)
        XCTAssertFalse(m.working)
    }

    func testLibsFailurePaths() async {
        let fake = FakeChannels(["ccm:read-file": m5JSON(#"{"kind":"denied"}"#)])
        let m = LibsModel(hub: hub(fake), root: "/r", kind: "npm")
        m.path = "/r/readme.md"
        await m.check()
        XCTAssertEqual(m.error, L.s("run.libs.unsupported"))
        XCTAssertEqual(fake.calls.count, 0)
        m.path = "/r/package.json"
        await m.check()
        XCTAssertEqual(m.error, L.s("run.libs.failed").replacingOccurrences(of: "{error}", with: "denied"))
        fake.set("ccm:read-file", m5JSON(#"{"kind":"text","text":"{\"dependencies\":{\"a\":\"1.0.0\"}}"}"#))
        fake.set("ccm:libs-check", m5JSON(#"{"ok":false,"error":"network"}"#))
        await m.check()
        XCTAssertEqual(m.rows.count, 1)
        XCTAssertNotNil(m.error)
        XCTAssertEqual(fake.called("ccm:libs-vulns"), 0)
    }
}

@MainActor
final class RunHistoryAndSendN1Tests: XCTestCase {
    private func model(_ fake: FakeChannels) async -> RunModel {
        let m = RunModel(hub: ChannelHub(channels: fake))
        m.cwd = "/r"
        await m.loading?.value
        await m.loadHistory()
        return m
    }

    func testPinAndDeleteHistory() async {
        let fake = FakeChannels(RunFixtures.replies.merging(["ccm:run-history-pin": .bool(true), "ccm:run-history-delete": .bool(false)]) { $1 })
        let m = await model(fake)
        let list = RunModel.ordered(m.history.value ?? [])
        XCTAssertEqual(list.map(\.id), ["h2", "h1"])
        await m.pin(list[0])
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:run-history-pin" }?.1, [.string("/r"), .string("h2"), .bool(false)])
        XCTAssertNil(m.historyNote)
        m.historyDelete = list[1]
        XCTAssertEqual(fake.called("ccm:run-history-delete"), 0)
        await m.deleteHistory()
        XCTAssertEqual(fake.called("ccm:run-history-delete"), 1)
        XCTAssertEqual(m.historyNote, L.s("run.hist.refused"))
        XCTAssertNil(m.historyDelete)
    }

    func testReleaseSendNeedsAnApkAndConfirm() async {
        let fake = FakeChannels([
            "ccm:release-build-plan": m5JSON(#"{"ok":true,"apps":[{"dir":"/r","name":"Demo","version":"1.2.0","green":true,"variants":["release"],"rows":[]}]}"#),
            "ccm:release-board": m5JSON(#"{"ok":true,"apps":[{"dir":"/r","lastBuild":{"name":"a.apk","path":"/r/a.apk","kind":"apk","versionName":"1.1.0"}}]}"#),
            "ccm:release-send": m5JSON(#"{"ok":false,"error":"blocked"}"#),
        ])
        let m = ReleaseBuildModel(hub: ChannelHub(channels: fake), root: "/r")
        await m.load()
        await m.send()
        XCTAssertEqual(fake.called("ccm:release-send"), 0)
        m.requestSend()
        XCTAssertEqual(fake.called("ccm:release-send"), 0)
        await m.send()
        XCTAssertEqual(fake.calls.last?.1, [.object(["root": .string("/r"), "path": .string("/r/a.apk"), "to": .string("phone"), "version": .string("1.1.0")])])
        XCTAssertNotNil(m.error)
        fake.set("ccm:release-send", m5JSON(#"{"ok":true,"to":"phone"}"#))
        m.requestSend()
        await m.send()
        XCTAssertEqual(m.info, L.s("release.sent"))
        XCTAssertNil(m.error)
    }
}

@MainActor
final class CheckStoreN1Tests: XCTestCase {
    static let scripts = m5JSON(#"{"groups":[{"source":"npm","items":[{"name":"lint","run":"npm run lint"},{"name":"bad"}]}]}"#)
    static let pick = CheckPick(source: "npm", name: "lint", run: "npm run lint")
    static let failed = m5JSON(#"{"ok":true,"code":1,"ms":12,"errorsTruncated":true,"errors":[{"file":"/r/a.ts","line":3,"col":2,"message":"token=abc","severity":"error"},{"file":"","line":1},{"file":"/r/a.ts","line":4,"message":"w","severity":"warning"}]}"#)

    func testOptionsAndResultAreMaskedAndMergedIntoProblems() async {
        let fake = FakeChannels(["ccm:scripts": Self.scripts, "ccm:check-run": Self.failed])
        let model = RunModel(hub: ChannelHub(channels: fake))
        model.mask = { $0.replacingOccurrences(of: "abc", with: "***") }
        await model.checks.open("/r")
        XCTAssertEqual(model.checks.options.value?.map(\.name), ["lint"])
        await model.checks.run("/r", Self.pick)
        let s = model.checks.state("/r")
        XCTAssertEqual(s?.phase, .failed(1))
        XCTAssertEqual(s?.errorCount, 1)
        XCTAssertEqual(s?.warningCount, 1)
        XCTAssertEqual(model.problemItems(under: "/r").map(\.message), ["token=***", "w"])
        XCTAssertTrue(model.problemItems(under: "/other").isEmpty)
        model.clearProblems(under: "/r")
        XCTAssertTrue(model.problemItems(under: "/r").isEmpty)
    }

    func testCancelTimeoutAndRefusals() async {
        let fake = FakeChannels(["ccm:check-cancel": .bool(true)])
        let hold = HoldChannels(fake)
        hold.hold("ccm:check-run")
        let store = CheckStore(hub: ChannelHub(channels: hold))
        let run = Task { await store.run("/r", Self.pick) }
        await hold.waitForCall()
        await store.run("/r", Self.pick)
        await store.cancel("/r")
        await store.cancel("/r")
        XCTAssertEqual(fake.called("ccm:check-cancel"), 1)
        store.close("/r")
        XCTAssertNotNil(store.state("/r"))
        hold.release(m5JSON(#"{"ok":false,"error":"cancelled"}"#))
        await run.value
        XCTAssertEqual(store.state("/r")?.phase, .cancelled)
        for (error, phase) in [("cancelled", CheckPhase.timedOut), ("busy", .refused("files.check.busy")), ("unknown-script", .refused("files.check.unknown")), ("x", .refused("files.check.failedToRun"))] {
            fake.set("ccm:check-run", .object(["ok": .bool(false), "error": .string(error)]))
            await store.run("/r", Self.pick)
            XCTAssertEqual(store.state("/r")?.phase, phase)
        }
        fake.fail("ccm:check-run", .offline)
        await store.run("/r", Self.pick)
        XCTAssertEqual(store.state("/r")?.phase, .refused("files.check.failedToRun"))
        store.close("/r")
        XCTAssertNil(store.state("/r"))
    }
}
