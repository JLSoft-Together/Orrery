import XCTest
import SwiftUI
import OrreryBridge
@testable import OrreryUI
@testable import FeatureRun

@MainActor
final class RunN1SceneTests: XCTestCase {
    private func json(_ s: String) -> JSONValue {
        (try? JSONDecoder().decode(JSONValue.self, from: Data(s.utf8))) ?? .null
    }

    private func channels() -> FakeChannels {
        var replies = RunFixtures.replies
        replies["ccm:run-settings"] = json(#"{"flutterSdk":"/Users/demo/flutter","androidSdk":null,"jdk":null,"flutterSdkProjects":{}}"#)
        replies["ccm:run-toolchain"] = json(#"{"checks":[{"name":"Flutter","status":"ok","summary":"3.27","messages":[]},{"name":"JDK","status":"error","summary":"missing","messages":[{"status":"error","text":"No JDK found"}]}]}"#)
        replies["ccm:env-check"] = json(#"{"ok":true,"template":{"name":".env.example"},"files":[{"name":".env","rows":[{"key":"API_KEY","status":"ok","line":1},{"key":"NEW_KEY","status":"missing"}]}]}"#)
        replies["ccm:i18n-scan"] = json(#"{"ok":true,"truncated":false,"sets":[{"kind":"arb","dir":"lib/l10n","base":{"locale":"en","keys":12},"locales":[{"locale":"vi","files":["lib/l10n/vi.arb"],"counts":{"missing":2,"extra":0,"same":1},"missing":[{"key":"a"},{"key":"b"}]}]}]}"#)
        return FakeChannels(replies)
    }

    func testToolDialogs() async {
        for (id, kind) in [("run-toolchain", RunSheetKind.toolchain), ("run-env", .env), ("run-i18n", .i18n)] {
            await SceneHarness.run(SceneSpec(id: id, width: 1000, height: 700, themes: [.orreryLight, .orreryDark])) { _, _ in
                let m = RunModel(hub: ChannelHub(channels: channels()))
                m.cwd = "/Users/demo/work/app"
                await m.loading?.value
                m.open(kind)
                await m.sheetTask?.value
                return RunSheetHost(model: m)
            }
        }
    }
}
