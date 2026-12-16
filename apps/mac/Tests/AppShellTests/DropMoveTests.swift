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
    func rename(_ from: URL, _ to: URL) -> Bool { log.append("rename \(from.path) -> \(to.path)"); return true }
    func copy(_ from: URL, _ to: URL) -> Bool { log.append("copy \(from.path) -> \(to.path)"); return copyOK }
    func relaunch(_ app: URL) { log.append("relaunch \(app.path)") }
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

    func testFullFlowTrashesOldCopyAndRemovesOriginal() {
        let env = FakeMoveEnv()
        env.present = ["/Applications/Orrery.app"]
        XCTAssertTrue(MoveToApplications.offer(env: env, texts: texts, now: 10))
        XCTAssertEqual(env.log, [
            "marker", "confirm",
            "rename /Applications/Orrery.app -> /Users/me/.Trash/Orrery 10.app",
            "copy /Users/me/Downloads/Orrery.app -> /Applications/Orrery.app",
            "rename /Users/me/Downloads/Orrery.app -> /Users/me/.Trash/Orrery 11.app",
            "relaunch /Applications/Orrery.app",
        ])
    }

    func testDmgOriginalIsKept() {
        let env = FakeMoveEnv()
        env.bundle = URL(fileURLWithPath: "/Volumes/Orrery/Orrery.app")
        XCTAssertTrue(MoveToApplications.offer(env: env, texts: texts, now: 1))
        XCTAssertFalse(env.log.contains { $0.hasPrefix("rename") })
    }

    func testDeclineAndCopyFailureAndAskedOnce() {
        let no = FakeMoveEnv()
        no.answer = false
        XCTAssertFalse(MoveToApplications.offer(env: no, texts: texts, now: 1))
        XCTAssertEqual(no.log, ["marker", "confirm"])
        XCTAssertFalse(MoveToApplications.offer(env: no, texts: texts, now: 2))
        XCTAssertEqual(no.log.count, 2)
        let bad = FakeMoveEnv()
        bad.copyOK = false
        XCTAssertFalse(MoveToApplications.offer(env: bad, texts: texts, now: 1))
        XCTAssertFalse(bad.log.contains { $0.hasPrefix("relaunch") })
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
