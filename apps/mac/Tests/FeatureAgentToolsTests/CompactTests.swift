import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureAgentTools

@MainActor
private final class Filled {
    var texts: [String] = []
    var busy = false
    var accept = true
    var dismissed = 0
}

@MainActor
final class CompactTests: XCTestCase {
    private let replies = ["ccm:handoff-list": #"[{"name":"HANDOFF-a.md","modifiedAt":1,"bytes":2048}]"#]

    private func model(_ box: Filled) -> CompactModel {
        let fake = FakeChannels(replies.mapValues { JSONValue.parse($0)! })
        let m = CompactModel(
            root: "/p", hub: ChannelHub(channels: fake), now: Date(timeIntervalSince1970: 0),
            isBusy: { box.busy },
            fill: { text in
                box.texts.append(text)
                return box.accept
            }
        )
        m.dismiss = { box.dismissed += 1 }
        return m
    }

    func testHandoffNameCarriesTheTime() {
        XCTAssertEqual(CompactModel.handoffName(Date(timeIntervalSince1970: 0), zone: TimeZone(identifier: "UTC")!), ".planning/HANDOFF-1970-01-01-0000.md")
    }

    func testEveryButtonFillsOneLineWithoutEnterAndCloses() async {
        for action in 0..<3 {
            let box = Filled()
            let m = model(box)
            await m.load()
            XCTAssertEqual(m.handoff.files.value?.map(\.name), ["HANDOFF-a.md"])
            switch action {
            case 0: await m.fillHandoff()
            case 1: await m.fillSlash()
            default: await m.fillResume("HANDOFF-a.md")
            }
            XCTAssertEqual(box.texts.count, 1)
            XCTAssertFalse(box.texts[0].contains("\n") || box.texts[0].contains("\r"))
            XCTAssertEqual(box.dismissed, 1)
        }
    }

    func testBusyAgentBlocksCompactButNotTheResumeLine() async {
        let box = Filled()
        let m = model(box)
        await m.load()
        box.busy = true
        await m.fillSlash()
        await m.fillHandoff()
        XCTAssertTrue(box.texts.isEmpty)
        XCTAssertTrue(m.busy)
        await m.fillResume("HANDOFF-a.md")
        XCTAssertEqual(box.texts.count, 1)
    }

    func testRefusedPaneKeepsTheDialogAndSaysSo() async {
        let box = Filled()
        box.accept = false
        let m = model(box)
        await m.fillSlash()
        XCTAssertTrue(m.failed)
        XCTAssertEqual(box.dismissed, 0)
    }

    func testNothingIsFilledAfterCloseOrForABadName() async {
        let box = Filled()
        let m = model(box)
        await m.fillResume("../secret.md")
        m.close()
        await m.fillSlash()
        XCTAssertTrue(box.texts.isEmpty)
    }
}
