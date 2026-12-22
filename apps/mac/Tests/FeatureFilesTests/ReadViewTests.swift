import AppKit
import XCTest
import OrreryBridge
@testable import FeatureFiles

private final class Selection: NSResponder, @preconcurrency NSServicesMenuRequestor {
    var text = ""

    override func validRequestor(forSendType sendType: NSPasteboard.PasteboardType?, returnType: NSPasteboard.PasteboardType?) -> Any? {
        text.isEmpty ? nil : self
    }

    func writeSelection(to pboard: NSPasteboard, types: [NSPasteboard.PasteboardType]) -> Bool {
        pboard.declareTypes([.string], owner: nil)
        return pboard.setString(text, forType: .string)
    }
}

@MainActor
final class ReadViewTests: XCTestCase {
    func testSelectionIsReadFromTheResponderWithoutTouchingTheClipboard() {
        let responder = Selection()
        responder.text = "beta"
        let count = NSPasteboard.general.changeCount
        XCTAssertEqual(SelectedText.of(responder), "beta")
        XCTAssertEqual(NSPasteboard.general.changeCount, count)
        responder.text = ""
        XCTAssertNil(SelectedText.of(responder))
        XCTAssertNil(SelectedText.of(nil))
    }

    func testOnlyASingleIdentifierCountsAsAWord() {
        XCTAssertEqual(SelectedText.word("  run_now\n"), "run_now")
        XCTAssertNil(SelectedText.word("a b"))
        XCTAssertNil(SelectedText.word("a.b"))
        XCTAssertNil(SelectedText.word("   "))
        XCTAssertNil(SelectedText.word(nil))
    }

    func testYamlPreviewKeepsKeyOrderAndReportsBadInput() {
        XCTAssertEqual(PreviewKind.of("/r/a.YML"), .yaml)
        XCTAssertEqual(PreviewKind.of("/r/a.yaml"), .yaml)
        guard case .json(let rows, let cut) = DocPreview.build(.yaml, "b: 1\na:\n  - x\n") else { return XCTFail() }
        XCTAssertFalse(cut)
        XCTAssertEqual(rows.compactMap(\.key), ["b", "a", "0"])
        XCTAssertEqual(rows.last?.value, "\"x\"")
        guard case .invalid = DocPreview.build(.yaml, "a: [1, 2") else { return XCTFail() }
        guard case .tooLarge = DocPreview.build(.yaml, String(repeating: "a", count: DocPreview.maxBytes + 1)) else { return XCTFail() }
    }
}

@MainActor
final class ExternalOpenTests: XCTestCase {
    func testWithoutChannelsThereIsNoExternalOpen() async {
        let model = FilesModel(root: "/tmp", source: LocalFileSource())
        XCTAssertFalse(model.canOpenExternal)
        await model.openExternal()
        XCTAssertNil(model.externalNote)
    }
}

extension ExternalOpenTests {
    func testRefusalAndFailureAreShownAndClearedOnSuccess() async {
        for (reply, note) in [("denied", "files.external.denied"), ("failed", "files.external.failed"), ("ok", nil)] as [(String, String?)] {
            let fake = FakeChannels(["ccm:open-path": .string(reply)])
            let model = FilesModel(root: "/tmp", source: LocalFileSource(), desk: EditorDesk(hub: ChannelHub(channels: fake)))
            await model.open("/tmp/does-not-exist.bin")
            await model.openExternal()
            XCTAssertEqual(model.externalNote, note)
        }
    }
}
