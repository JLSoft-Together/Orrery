import AppKit
import XCTest
@testable import AppShell

@MainActor
final class MoveCancelTests: XCTestCase {
    private final class Log {
        var spawned: [RelaunchCommand] = []
        var asked: [String] = []
        var quits = 0
        var answer = false
    }

    private let old = URL(fileURLWithPath: "/Users/me/Downloads/Orrery.app")
    private let target = URL(fileURLWithPath: "/Applications/Orrery.app")

    private func make(_ log: Log) -> (AppController, FakeMoveEnv) {
        _ = NSApplication.shared
        let controller = AppController()
        controller.relaunch = RelaunchIntent(command: { [old] in Relaunch.command(bundle: old, pid: 42, env: [:]) }, spawn: { log.spawned.append($0); return true })
        controller.moveDoors = MoveDoors(ask: { log.asked.append($0.path); return log.answer }, quit: { log.quits += 1 }, later: { $0() })
        let env = FakeMoveEnv()
        env.present = [target.path]
        return (controller, env)
    }

    private func moveThenCancel(_ controller: AppController, _ env: FakeMoveEnv) {
        XCTAssertTrue(controller.armMove(to: target, env: env, pid: 42, vars: [:]))
        controller.settleQuit(false)
    }

    func testACancelledMoveSaysWhereTheCopyIsAndReopensItWithoutCopyingAgain() {
        let log = Log()
        let (controller, env) = make(log)
        log.answer = true
        moveThenCancel(controller, env)
        XCTAssertEqual(log.asked, [target.path])
        XCTAssertEqual(log.quits, 1)
        XCTAssertTrue(env.log.isEmpty)
        controller.relaunch.quitApproved()
        XCTAssertEqual(log.spawned.map(\.arguments.last), [target.path])
        XCTAssertEqual(env.log.count, 1)
        XCTAssertTrue(env.log[0].hasPrefix("rename \(old.path) -> /Users/me/.Trash/"))
    }

    func testCancellingTheReopenAsksAgainAndStillNeverCopies() {
        let log = Log()
        let (controller, env) = make(log)
        log.answer = true
        moveThenCancel(controller, env)
        controller.settleQuit(false)
        XCTAssertEqual(log.asked, [target.path, target.path])
        XCTAssertTrue(log.spawned.isEmpty)
        XCTAssertTrue(env.log.isEmpty)
    }

    func testLaterLeavesEverythingAndAPlainQuitStaysQuiet() {
        let log = Log()
        let (controller, env) = make(log)
        moveThenCancel(controller, env)
        XCTAssertEqual(log.quits, 0)
        controller.settleQuit(false)
        XCTAssertEqual(log.asked, [target.path])
        controller.relaunch.quitApproved()
        XCTAssertTrue(log.spawned.isEmpty)
        XCTAssertTrue(env.log.isEmpty)
    }

    func testRestartingAfterACancelledMoveOpensTheCopyInApplications() {
        let log = Log()
        let (controller, env) = make(log)
        moveThenCancel(controller, env)
        XCTAssertTrue(env.log.isEmpty)
        controller.relaunch.arm()
        controller.relaunch.quitApproved()
        XCTAssertEqual(log.spawned.map(\.arguments.last), [target.path])
    }

    func testACopyDeletedAfterLaterRestartsTheRunningAppAndTrashesNothing() {
        let log = Log()
        let (controller, env) = make(log)
        moveThenCancel(controller, env)
        env.present = []
        controller.relaunch.arm()
        controller.relaunch.quitApproved()
        XCTAssertEqual(log.spawned.map(\.arguments.last), [old.path])
        XCTAssertTrue(env.log.isEmpty)
    }

    func testACopyGoneBeforeTheQuitIsCancelledIsNotOffered() {
        let log = Log()
        let (controller, env) = make(log)
        XCTAssertTrue(controller.armMove(to: target, env: env, pid: 42, vars: [:]))
        env.present = []
        controller.settleQuit(false)
        XCTAssertTrue(log.asked.isEmpty)
    }

    func testACopyThatCannotRunIsNotUsed() {
        let log = Log()
        let (controller, env) = make(log)
        moveThenCancel(controller, env)
        env.broken = [target.path]
        controller.relaunch.arm()
        controller.relaunch.quitApproved()
        XCTAssertEqual(log.spawned.map(\.arguments.last), [old.path])
        XCTAssertTrue(env.log.isEmpty)
    }

    func testOnlyABundleWithAnExecutableBinaryCanRun() throws {
        let files = FileManager.default
        let app = files.temporaryDirectory.appendingPathComponent("runnable-\(UUID().uuidString).app")
        defer { try? files.removeItem(at: app) }
        let contents = app.appendingPathComponent("Contents")
        let binary = contents.appendingPathComponent("MacOS/Orrery")
        XCTAssertFalse(MoveToApplications.runnableBundle(app))
        try files.createDirectory(at: binary.deletingLastPathComponent(), withIntermediateDirectories: true)
        try PropertyListSerialization.data(fromPropertyList: ["CFBundleExecutable": "Orrery"], format: .xml, options: 0)
            .write(to: contents.appendingPathComponent("Info.plist"))
        XCTAssertFalse(MoveToApplications.runnableBundle(app))
        try Data("x".utf8).write(to: binary)
        XCTAssertFalse(MoveToApplications.runnableBundle(app))
        try files.setAttributes([.posixPermissions: 0o755], ofItemAtPath: binary.path)
        XCTAssertTrue(MoveToApplications.runnableBundle(app))
    }

    func testACancelledQuitWithoutAMoveSaysNothing() {
        let log = Log()
        let (controller, _) = make(log)
        controller.relaunch.arm()
        controller.settleQuit(false)
        XCTAssertTrue(log.asked.isEmpty)
    }
}
