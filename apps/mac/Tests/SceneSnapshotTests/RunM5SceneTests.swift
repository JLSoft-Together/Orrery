import XCTest
import SwiftUI
import OrreryBridge
@testable import OrreryUI
@testable import FeatureRun
@testable import FeatureFiles

@MainActor
final class RunM5SceneTests: XCTestCase {
    private func json(_ s: String) -> JSONValue {
        (try? JSONDecoder().decode(JSONValue.self, from: Data(s.utf8))) ?? .null
    }

    private func spec(_ id: String, height: Int = 700) -> SceneSpec {
        SceneSpec(id: id, width: 1000, height: height, themes: [.orreryLight, .orreryDark])
    }

    private func channels() -> FakeChannels {
        var replies = RunFixtures.replies
        replies["ccm:run-configs"] = json(#"[{"id":"c1","name":"staging","type":"flutter","cwd":"/Users/demo/work/app","shared":false,"env":{"API_KEY":"hidden-value","FLAGS":"x"},"beforeLaunch":[],"entrypoint":"lib/main.dart","device":"selected","mode":"debug","flavor":"staging","args":"","attachArgs":""},{"id":"c2","name":"serve","type":"custom","cwd":"/Users/demo/work/app","command":"npm run dev","env":{},"beforeLaunch":[]}]"#)
        replies["ccm:run-config-import"] = json(#"[{"id":"imp-1","name":"main.dart","type":"flutter","cwd":"/Users/demo/work/app","entrypoint":"lib/main.dart","mode":"debug","args":"--dart-define=KEY=abc","env":{}},{"id":"c2","name":"serve","type":"custom","cwd":"/Users/demo/work/app","command":"npm run dev","env":{}}]"#)
        replies["ccm:release-check"] = json(#"{"ok":true,"apps":[{"name":"Demo","dir":"/Users/demo/work/app","findings":[{"rule":"cert","section":"signing","status":"ok","detail":"debugKey","params":{}},{"rule":"admob-test","section":"ads","status":"fail","detail":"release","file":"android/app/src/main/AndroidManifest.xml","line":12}]}]}"#)
        replies["ccm:release-build-plan"] = json(#"{"ok":true,"apps":[{"dir":"/Users/demo/work/app","name":"Demo","version":"1.2.0","variants":["release","noAds"],"green":true,"rows":[{"id":"keystore","status":"ok","detail":"key.properties found"},{"id":"admobTest","status":"warn","detail":"test id in debug"}]}]}"#)
        replies["ccm:release-board"] = json(#"{"ok":true,"apps":[{"dir":"/Users/demo/work/app","lastBuild":{"name":"app-release.apk","path":"/Users/demo/work/app/build/app-release.apk","kind":"apk","fileSize":20971520,"versionName":"1.1.0"}}]}"#)
        replies["ccm:run-emulators"] = json(#"[{"id":"Pixel_8_API_35","name":"Pixel 8 API 35","source":"adb"},{"id":"apple_ios_simulator","name":"iOS Simulator","source":"flutter"}]"#)
        replies["ccm:build-pick"] = .string("/Users/demo/work/app/build/app-release.apk")
        replies["ccm:build-check"] = json(#"{"ok":true,"blocked":true,"skipped":false,"entry":{"id":"e1","name":"app-release.apk","applicationId":"dev.demo.app","versionName":"1.2.0","versionCode":12,"fileSize":20971520,"status":"fail","checks":[{"id":"manifest","status":"ok","reason":"read","source":"manifest"},{"id":"debuggable","status":"fail","reason":"debuggable","source":"manifest"}]}}"#)
        replies["ccm:apk-pick"] = .string("/Users/demo/Downloads/app.apk")
        replies["ccm:apk-compare"] = json(#"{"ok":true,"other":{"dexMethods":1000,"manifest":{"pkg":"dev.demo.app","permissions":[]}},"diff":{"before":{"fileSize":1048576,"versionName":"1.0"},"after":{"fileSize":2097152,"versionName":"1.1"},"groups":[],"addedCount":0,"removedCount":0,"changedCount":0}}"#)
        replies["ccm:apk-analyze"] = json(#"{"ok":true,"report":{"fileSize":20971520,"manifest":{"pkg":"dev.demo.app","versionName":"1.2.0"}}}"#)
        replies["ccm:dev-install"] = json(#"{"ok":false,"error":"signature"}"#)
        return FakeChannels(replies)
    }

    private func model() async -> RunModel {
        let m = RunModel(hub: ChannelHub(channels: channels()))
        m.cwd = "/Users/demo/work/app"
        await m.loading?.value
        return m
    }

    func testRunPaneWithProblems() async {
        await SceneHarness.run(spec("run-problems", height: 800)) { _, _ in
            let m = await model()
            m.handle(ChannelEvent(name: "ccm:run-event", payload: json(#"{"type":"session","session":{"id":"s1","configId":"c1","type":"android","cwd":"/Users/demo/work/app","state":"failed","startedAt":1}}"#)))
            for (file, line, severity) in [("app/src/Main.kt", 42, "error"), ("app/src/Theme.kt", 7, "warning")] {
                m.handle(ChannelEvent(name: "ccm:run-event", payload: json(#"{"type":"error","sessionId":"s1","error":{"file":"\#(file)","line":\#(line),"col":3,"message":"Unresolved reference: total","severity":"\#(severity)"}}"#)))
            }
            XCTAssertEqual(m.problemItems.count, 2)
            XCTAssertNil(m.errorMessage)
            return RunView(model: m)
        }
    }

    func testRunDialogs() async {
        for (id, kind) in [("run-config", RunSheetKind.config), ("run-import", .imports), ("run-release-check", .check), ("run-release", .release), ("run-emulators", .emulators)] {
            await SceneHarness.run(spec(id)) { _, _ in
                let m = await model()
                m.open(kind)
                await m.sheetTask?.value
                return RunSheetHost(model: m)
            }
        }
    }

    func testBuildAndApkDialogs() async {
        await SceneHarness.run(spec("run-build")) { _, _ in
            let m = BuildCheckModel(hub: ChannelHub(channels: channels()), root: "/Users/demo/work/app")
            await m.pick()
            return BuildCheckDialog(model: m) {}
        }
        await SceneHarness.run(spec("run-apk")) { _, _ in
            let m = ApkCompareModel(hub: ChannelHub(channels: channels()))
            await m.pick(.older)
            await m.pick(.newer)
            return ApkCompareDialog(model: m) {}
        }
    }

    func testInstallDialog() async {
        await SceneHarness.run(spec("device-install")) { _, _ in
            let m = DevicesModel(hub: ChannelHub(channels: channels()))
            await m.reload()
            m.toggleAll()
            await m.startInstall()
            await m.confirmInstall()
            return DeviceInstallDialog(model: m, flow: m.install!)
        }
    }

    func testRevealMarksTheLine() async {
        let root = WorkspaceSceneTests.repo
        let m = FilesModel(root: root, source: SampleFileSource())
        await m.start()
        await m.open(root + "/src/fold.rs")
        m.reveal(path: root + "/src/other.rs", line: 2)
        XCTAssertNil(m.focusLine)
        m.reveal(path: root + "/src/fold.rs", line: 2)
        XCTAssertEqual(m.focusLine, 1)
        await m.open(root + "/src/fold.rs")
        await m.open(root + "/README.md")
        XCTAssertNil(m.focusLine)
    }
}
