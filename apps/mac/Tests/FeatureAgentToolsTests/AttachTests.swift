import AppKit
import XCTest
import OrreryBridge
@testable import FeatureAgentTools

@MainActor
final class AttachTests: XCTestCase {
    private var dir: URL!

    override func setUpWithError() throws {
        dir = FileManager.default.temporaryDirectory.appendingPathComponent("attach-\(UUID().uuidString)")
    }

    override func tearDownWithError() throws {
        try? FileManager.default.removeItem(at: dir)
    }

    private func model(_ reply: JSONValue) -> (AttachModel, FakeChannels) {
        let fake = FakeChannels(["ccm:pick-files": reply])
        return (AttachModel(hub: ChannelHub(channels: fake), dir: dir), fake)
    }

    func testPickAddsOnceUpToTheMax() async {
        let (m, fake) = model(.array([.string("/a"), .string("/a"), .string("/b c")]))
        await m.pick()
        XCTAssertEqual(m.items, ["/a", "/b c"])
        XCTAssertEqual(fake.called("ccm:pick-files"), 1)
        XCTAssertEqual(m.add((0..<80).map { "/f\($0)" }), AttachModel.maxItems - 2)
        XCTAssertEqual(m.items.count, AttachModel.maxItems)
    }

    func testInsertQuotesPathsMarksThemSentAndClears() async {
        let (m, _) = model(.array([.string("/a"), .string("/b c")]))
        var pasted: [String] = []
        m.insert = { pasted.append($0) }
        await m.pick()
        m.send()
        XCTAssertTrue(pasted.isEmpty)
        m.canInsert = { true }
        m.toggle("/b c")
        m.send()
        XCTAssertEqual(pasted, ["'/b c'"])
        XCTAssertEqual(AttachModel.quote("/x/$(id).png"), "'/x/$(id).png'")
        XCTAssertEqual(m.sent, ["/b c"])
        m.clearSent()
        XCTAssertEqual(m.items, ["/a"])
        m.send()
        XCTAssertEqual(pasted.last, "/a")
        m.remove("/a")
        XCTAssertTrue(m.items.isEmpty)
    }

    func testPastedImageIsSavedAndAnEmptyClipboardAddsNothing() {
        let (m, _) = model(.array([]))
        m.clipboardFiles = { [] }
        m.clipboard = { nil }
        m.paste()
        XCTAssertTrue(m.items.isEmpty)
        XCTAssertNotNil(m.note)
        m.clipboard = { Data([1, 2, 3]) }
        m.paste()
        XCTAssertEqual(m.items.count, 1)
        XCTAssertEqual(try? Data(contentsOf: URL(fileURLWithPath: m.items[0])), Data([1, 2, 3]))
    }

    func testDroppedAndCopiedFilesAreAdded() {
        let (m, _) = model(.array([]))
        XCTAssertFalse(m.drop([URL(string: "https://example.com/a.png")!]))
        XCTAssertTrue(m.drop([URL(fileURLWithPath: "/a.png")]))
        m.clipboardFiles = { ["/a.png", "/b.png"] }
        m.clipboard = { Data([1]) }
        m.paste()
        XCTAssertEqual(m.items, ["/a.png", "/b.png"])
    }

    func testImagesPastedInAPaneShowAsSentOnlyForThatPane() {
        let (m, _) = model(.array([]))
        var inserted: [String] = []
        m.insert = { inserted.append($0) }
        m.canInsert = { true }
        m.clipboardFiles = { [] }
        m.clipboard = { Data([1, 2, 3]) }
        m.keepPasted(pane: "a")
        XCTAssertTrue(m.items.isEmpty)
        m.drop([URL(fileURLWithPath: "/mine.png")])
        m.show(pane: "a", live: ["a", "b"])
        XCTAssertEqual(m.items.count, 2)
        XCTAssertEqual(m.sent, [m.items[0]])
        XCTAssertEqual(try? Data(contentsOf: URL(fileURLWithPath: m.items[0])), Data([1, 2, 3]))
        m.send()
        XCTAssertEqual(inserted, ["/mine.png"])
        m.send()
        XCTAssertEqual(inserted.count, 1)
        m.show(pane: "b", live: ["a", "b"])
        XCTAssertEqual(m.items, ["/mine.png"])
        m.show(pane: "a", live: ["a", "b"])
        m.clearSent()
        m.show(pane: "a", live: ["a", "b"])
        XCTAssertTrue(m.items.isEmpty)
    }

    func testPastedFilesKeepOnlyImagesAndAClosedPaneIsForgotten() {
        let (m, _) = model(.array([]))
        m.clipboard = { Data([1]) }
        m.clipboardFiles = { ["/shot.png", "/notes.txt"] }
        m.keepPasted(pane: "a")
        m.show(pane: "a", live: ["a"])
        XCTAssertEqual(m.items, ["/shot.png"])
        m.show(pane: nil, live: [])
        m.show(pane: "a", live: ["a"])
        XCTAssertTrue(m.items.isEmpty)
    }

    func testThumbIsSmallForImagesAndMissingForOtherFiles() async throws {
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let rep = try XCTUnwrap(NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 800, pixelsHigh: 400, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0))
        let png = dir.appendingPathComponent("a.png")
        try XCTUnwrap(rep.representation(using: .png, properties: [:])).write(to: png)
        let text = dir.appendingPathComponent("b.txt")
        try Data("hi".utf8).write(to: text)
        let thumb = await AttachThumb.load(png.path)
        XCTAssertEqual(thumb?.image.width, AttachThumb.maxSide)
        XCTAssertEqual(thumb?.image.height, AttachThumb.maxSide / 2)
        let none = await AttachThumb.load(text.path)
        XCTAssertNil(none)
    }
}
