import XCTest
@testable import AppShell
import OrreryBridge

final class DropPathsTests: XCTestCase {
    func testOnlyFileURLsDedupedAndCapped() {
        let urls = [URL(fileURLWithPath: "/a/b.txt"), URL(string: "https://x.dev/f")!, URL(fileURLWithPath: "/a/./b.txt"), URL(fileURLWithPath: "/c")]
        XCTAssertEqual(DropPaths.extract(urls), ["/a/b.txt", "/c"])
        let many = (0..<300).map { URL(fileURLWithPath: "/f/\($0)") }
        XCTAssertEqual(DropPaths.extract(many).count, DropPaths.maxFiles)
    }

    func testQuoting() {
        XCTAssertEqual(DropPaths.quote("/a/b.txt"), "/a/b.txt")
        XCTAssertEqual(DropPaths.quote("/a b/it's"), "'/a b/it'\\''s'")
        XCTAssertEqual(DropPaths.text(["/x", "/y z"]), "/x '/y z'")
    }
}

final class FakeMoveEnv: MoveEnv, @unchecked Sendable {
    var packaged = true
    var home = URL(fileURLWithPath: "/Users/me")
    var bundle: URL? = URL(fileURLWithPath: "/Users/me/Downloads/Orrery.app")
    var markerExists = false
    var answer = true
    var present: Set<String> = []
    var copyOK = true
    var log: [String] = []

    func writeMarker() { log.append("marker"); markerExists = true }
    func confirm(_ texts: MoveTexts) -> Bool { log.append("confirm"); return answer }
    func exists(_ url: URL) -> Bool { present.contains(url.path) }
    var broken: Set<String> = []
    func runnable(_ url: URL) -> Bool { present.contains(url.path) && !broken.contains(url.path) }
    var stuck: String?
    func rename(_ from: URL, _ to: URL) -> Bool { log.append("rename \(from.path) -> \(to.path)"); return from.path != stuck }
    func copy(_ from: URL, _ to: URL) -> Bool { log.append("copy \(from.path) -> \(to.path)"); return copyOK }
    func remove(_ url: URL) { log.append("remove \(url.path)") }
}

final class MoveToApplicationsTests: XCTestCase {
    let texts = MoveTexts(title: "t", detail: "d", confirm: "c", later: "l")

    func testShouldOfferOnlyPackagedOutsideApplicationsOnce() {
        let home = URL(fileURLWithPath: "/Users/me")
        let dl = URL(fileURLWithPath: "/Users/me/Downloads/Orrery.app")
        XCTAssertTrue(MoveToApplications.shouldOffer(packaged: true, bundle: dl, home: home, asked: false))
        XCTAssertFalse(MoveToApplications.shouldOffer(packaged: true, bundle: dl, home: home, asked: true))
        XCTAssertFalse(MoveToApplications.shouldOffer(packaged: false, bundle: dl, home: home, asked: false))
        XCTAssertFalse(MoveToApplications.shouldOffer(packaged: true, bundle: nil, home: home, asked: false))
        XCTAssertFalse(MoveToApplications.shouldOffer(packaged: true, bundle: URL(fileURLWithPath: "/Applications/Orrery.app"), home: home, asked: false))
        XCTAssertFalse(MoveToApplications.shouldOffer(packaged: true, bundle: URL(fileURLWithPath: "/Users/me/Applications/Orrery.app"), home: home, asked: false))
    }

    func testRemovableAndTrashPath() {
        XCTAssertFalse(MoveToApplications.removableOriginal(URL(fileURLWithPath: "/Volumes/Orrery/Orrery.app")))
        XCTAssertFalse(MoveToApplications.removableOriginal(URL(fileURLWithPath: "/private/var/folders/x/T/AppTranslocation/A/d/Orrery.app")))
        XCTAssertTrue(MoveToApplications.removableOriginal(URL(fileURLWithPath: "/Users/me/Downloads/Orrery.app")))
        XCTAssertEqual(MoveToApplications.trashPath(home: URL(fileURLWithPath: "/Users/me"), bundle: URL(fileURLWithPath: "/Applications/Orrery.app"), stamp: 7).path, "/Users/me/.Trash/Orrery 7.app")
        XCTAssertEqual(MoveToApplications.target(of: URL(fileURLWithPath: "/Users/me/Downloads/Orrery Preview.app")).path, "/Applications/Orrery Preview.app")
    }

    private let copied = "copy /Users/me/Downloads/Orrery.app -> /Applications/.Orrery 10.app"
    private let trashedOld = "rename /Applications/Orrery.app -> /Users/me/.Trash/Orrery 10.app"
    private let placed = "rename /Applications/.Orrery 10.app -> /Applications/Orrery.app"
    private let cleaned = "remove /Applications/.Orrery 10.app"

    func testFullFlowReplacesTheOldCopyAndLeavesTheRunningOne() {
        let env = FakeMoveEnv()
        env.present = ["/Applications/Orrery.app"]
        XCTAssertEqual(MoveToApplications.offer(env: env, texts: texts, now: 10)?.path, "/Applications/Orrery.app")
        XCTAssertEqual(env.log, ["marker", "confirm", copied, trashedOld, placed])
    }

    func testAFailedReplacementPutsTheOldCopyBack() {
        let env = FakeMoveEnv()
        env.present = ["/Applications/Orrery.app"]
        env.stuck = "/Applications/.Orrery 10.app"
        XCTAssertNil(MoveToApplications.offer(env: env, texts: texts, now: 10))
        XCTAssertEqual(env.log.suffix(4), [trashedOld, placed, "rename /Users/me/.Trash/Orrery 10.app -> /Applications/Orrery.app", cleaned])
        let locked = FakeMoveEnv()
        locked.present = ["/Applications/Orrery.app"]
        locked.stuck = "/Applications/Orrery.app"
        XCTAssertNil(MoveToApplications.offer(env: locked, texts: texts, now: 10))
        XCTAssertEqual(locked.log.suffix(3), [copied, trashedOld, cleaned])
    }

    func testTheOriginalIsTrashedUnlessItIsOnADmg() {
        let env = FakeMoveEnv()
        MoveToApplications.trashOriginal(env: env, now: 11)
        XCTAssertEqual(env.log, ["rename /Users/me/Downloads/Orrery.app -> /Users/me/.Trash/Orrery 11.app"])
        let dmg = FakeMoveEnv()
        dmg.bundle = URL(fileURLWithPath: "/Volumes/Orrery/Orrery.app")
        MoveToApplications.trashOriginal(env: dmg, now: 11)
        XCTAssertTrue(dmg.log.isEmpty)
    }

    func testDeclineAndCopyFailureAndAskedOnce() {
        let no = FakeMoveEnv()
        no.answer = false
        XCTAssertNil(MoveToApplications.offer(env: no, texts: texts, now: 1))
        XCTAssertEqual(no.log, ["marker", "confirm"])
        XCTAssertNil(MoveToApplications.offer(env: no, texts: texts, now: 2))
        XCTAssertEqual(no.log.count, 2)
        let bad = FakeMoveEnv()
        bad.copyOK = false
        bad.present = ["/Applications/Orrery.app"]
        XCTAssertNil(MoveToApplications.offer(env: bad, texts: texts, now: 10))
        XCTAssertEqual(bad.log, ["marker", "confirm", copied, cleaned])
    }
}

final class PaneDropSinkTests: XCTestCase {
    func testDropPastesQuotedPathsWithoutEnter() async {
        let input = RecordingPaneInput()
        let sink = PaneDropSink(input: input)
        let r = await sink.dropped(paths: ["/a/b", "/c d"], into: .tab("t1"))
        XCTAssertEqual(r, .pasted)
        let sent = await input.sent
        XCTAssertEqual(sent.first?.1, "/a/b '/c d'")
        let none = await sink.dropped(paths: [], into: .tab("t1"))
        XCTAssertEqual(none, .unavailable)
    }
}
