import AppKit
import XCTest
@testable import E2EBridge
import OrreryBridge

final class CommonTests: XCTestCase {
    func testNotifyLogRowsAndSince() {
        let log = NoticeLog()
        log.record(kind: "notification", title: "A", body: "b1")
        log.record(kind: "toast", title: "B", body: "b2")
        let all = E2ECommon.notifyLog(since: nil, log: log).array ?? []
        XCTAssertEqual(all.count, 2)
        XCTAssertEqual(all[0]["kind"]?.string, "notification")
        XCTAssertEqual(all[1]["seq"]?.number, 2)
        XCTAssertEqual(all[1]["masked"]?.bool, true)
        XCTAssertEqual(E2ECommon.notifyLog(since: 1, log: log).array?.count, 1)
        XCTAssertEqual(E2ECommon.notifyLog(since: 9, log: log).array?.count, 0)
    }

    func testNotifyLogRowsCarryTheNoticeIdAndWhetherItCanBeAnswered() {
        let log = NoticeLog()
        log.record(kind: "notification", title: "A", body: "b", id: "notice:t1", reply: true)
        log.record(kind: "notification", title: "B", body: "b")
        let all = E2ECommon.notifyLog(since: nil, log: log).array ?? []
        XCTAssertEqual(all[0]["id"]?.string, "notice:t1")
        XCTAssertEqual(all[0]["reply"]?.bool, true)
        XCTAssertNil(all[1]["id"])
        XCTAssertEqual(all[1]["reply"]?.bool, false)
    }

    func testNoticeLogKeepsOnlyCapacity() {
        let log = NoticeLog()
        for i in 0..<(NoticeLog.capacity + 20) { log.record(kind: "n", title: "\(i)", body: "") }
        let rows = log.since(0)
        XCTAssertEqual(rows.count, NoticeLog.capacity)
        XCTAssertEqual(rows.first?.title, "20")
    }

    func testAnswersQueueInOrderAndByName() throws {
        let a = DialogAnswers()
        _ = try E2ECommon.answer(dialog: "confirm", value: .string("ok"), answers: a)
        let r = try E2ECommon.answer(dialog: "confirm", value: .string("cancel"), answers: a)
        XCTAssertEqual(r["pending"]?.number, 2)
        XCTAssertEqual(a.take(["Delete?", "confirm"]), .string("ok"))
        XCTAssertEqual(a.take(["confirm"]), .string("cancel"))
        XCTAssertNil(a.take(["confirm"]))
        XCTAssertThrowsError(try E2ECommon.answer(dialog: "", value: .null, answers: a))
    }

    func testConfirmAndPickValueMapping() {
        let b = ["Delete", "Keep"]
        XCTAssertEqual(DialogAnswers.confirmIndex(.string("ok"), buttons: b, cancel: 1), 0)
        XCTAssertEqual(DialogAnswers.confirmIndex(.string("cancel"), buttons: b, cancel: 1), 1)
        XCTAssertEqual(DialogAnswers.confirmIndex(.string("Keep"), buttons: b, cancel: 5), 1)
        XCTAssertEqual(DialogAnswers.confirmIndex(.number(1), buttons: b, cancel: 5), 1)
        XCTAssertEqual(DialogAnswers.confirmIndex(.number(9), buttons: b, cancel: 5), 5)
        XCTAssertEqual(DialogAnswers.confirmIndex(.bool(false), buttons: b, cancel: 1), 1)
        XCTAssertEqual(DialogAnswers.pickPaths(.string("/tmp/x")), ["/tmp/x"])
        XCTAssertNil(DialogAnswers.pickPaths(.string("cancel")))
        XCTAssertEqual(DialogAnswers.pickPaths(.array([.string("/a"), .string("/b")])), ["/a", "/b"])
    }

    @MainActor
    func testMenuResolveAndPerform() throws {
        _ = NSApplication.shared
        let target = MenuProbe()
        let root = NSMenu()
        let file = NSMenuItem(title: "File", action: nil, keyEquivalent: "")
        let sub = NSMenu(title: "File")
        sub.autoenablesItems = false
        let open = NSMenuItem(title: "Open…", action: #selector(MenuProbe.hit), keyEquivalent: "")
        open.target = target
        let off = NSMenuItem(title: "Disabled", action: #selector(MenuProbe.hit), keyEquivalent: "")
        off.target = target
        off.isEnabled = false
        sub.addItem(open)
        sub.addItem(.separator())
        sub.addItem(off)
        file.submenu = sub
        root.addItem(file)
        root.autoenablesItems = false
        try E2EMenu.perform(["file", "Open"], in: root)
        XCTAssertEqual(target.hits, 1)
        XCTAssertThrowsError(try E2EMenu.perform(["File", "Disabled"], in: root)) { XCTAssertEqual(($0 as? E2EFailure)?.code, .disabled) }
        XCTAssertThrowsError(try E2EMenu.perform(["File", "Nope"], in: root)) { XCTAssertEqual(($0 as? E2EFailure)?.code, .notFound) }
        XCTAssertThrowsError(try E2EMenu.perform(["File"], in: root)) { XCTAssertEqual(($0 as? E2EFailure)?.code, .badArgs) }
        XCTAssertThrowsError(try E2EMenu.perform([], in: root))
        XCTAssertEqual(target.hits, 1)
    }
}

@MainActor
final class MenuProbe: NSObject {
    var hits = 0
    @objc func hit() { hits += 1 }
}
