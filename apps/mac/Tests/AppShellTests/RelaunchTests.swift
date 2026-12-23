import AppKit
import XCTest
import OrreryBridge
@testable import AppShell

@MainActor
final class RelaunchTests: XCTestCase {
    private final class Log {
        var spawned: [RelaunchCommand] = []
    }

    private let bundle = URL(fileURLWithPath: "/Applications/Orrery Preview.app")

    private func intent(_ log: Log) -> RelaunchIntent {
        RelaunchIntent(command: { [bundle] in Relaunch.command(bundle: bundle, pid: 42, env: [:]) }, spawn: { log.spawned.append($0); return true })
    }

    func testCommandReopensOnlyARealAppBundleAndKeepsTheDataDir() {
        XCTAssertNil(Relaunch.command(bundle: URL(fileURLWithPath: "/tmp/build/debug"), pid: 42, env: [:]))
        XCTAssertNil(Relaunch.command(bundle: bundle, pid: 0, env: [:]))
        let plain = Relaunch.command(bundle: bundle, pid: 42, env: [:])!
        XCTAssertEqual(plain.arguments, ["-c", Relaunch.script, "orrery-relaunch", "42", "/Applications/Orrery Preview.app"])
        XCTAssertFalse(Relaunch.script.contains("Orrery Preview"))
        let data = Relaunch.command(bundle: bundle, pid: 42, env: ["CCM_DATA_DIR": "/tmp/a b"])!
        XCTAssertEqual(Array(data.arguments.suffix(3)), ["--env", "CCM_DATA_DIR=/tmp/a b", "/Applications/Orrery Preview.app"])
    }

    func testScriptOpensOnlyAfterTheOldProcessIsGone() throws {
        let old = Process()
        old.executableURL = URL(fileURLWithPath: "/bin/sleep")
        old.arguments = ["1"]
        try old.run()
        let script = Relaunch.script.replacingOccurrences(of: "/usr/bin/open -n", with: "/bin/echo")
        let helper = Process()
        let out = Pipe()
        helper.executableURL = URL(fileURLWithPath: "/bin/sh")
        helper.arguments = ["-c", script, "t", String(old.processIdentifier), "/x y.app"]
        helper.standardOutput = out
        try helper.run()
        old.waitUntilExit()
        let text = String(decoding: out.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
        helper.waitUntilExit()
        XCTAssertFalse(old.isRunning)
        XCTAssertEqual(text, "/x y.app\n")
        XCTAssertEqual(helper.terminationStatus, 0)
    }

    func testOnlyAnArmedAndApprovedQuitSpawnsOnce() {
        let log = Log()
        var i = intent(log)
        i.quitApproved()
        XCTAssertTrue(log.spawned.isEmpty)
        i.arm()
        i.cancel()
        i.quitApproved()
        XCTAssertTrue(log.spawned.isEmpty)
        i.arm()
        i.quitApproved()
        i.quitApproved()
        XCTAssertEqual(log.spawned.count, 1)
    }

    func testAMovedAppReopensFromApplicationsAndTrashesTheOriginalOnlyWhenTheQuitGoesOn() {
        _ = NSApplication.shared
        let log = Log()
        let env = FakeMoveEnv()
        let controller = AppController()
        controller.relaunch = intent(log)
        controller.moveDoors.later = { _ in }
        let target = URL(fileURLWithPath: "/Applications/Orrery.app")
        env.present = [target.path]
        XCTAssertFalse(controller.armMove(to: URL(fileURLWithPath: "/tmp/x"), env: env, pid: 42, vars: [:]))
        XCTAssertTrue(controller.armMove(to: target, env: env, pid: 42, vars: [:]))
        controller.settleQuit(false)
        controller.relaunch.quitApproved()
        XCTAssertTrue(log.spawned.isEmpty)
        XCTAssertTrue(env.log.isEmpty)
        XCTAssertTrue(controller.armMove(to: target, env: env, pid: 42, vars: [:]))
        XCTAssertTrue(env.log.isEmpty)
        controller.relaunch.quitApproved()
        XCTAssertEqual(log.spawned.map(\.arguments), [["-c", Relaunch.script, "orrery-relaunch", "42", "/Applications/Orrery.app"]])
        XCTAssertEqual(env.log.count, 1)
        XCTAssertTrue(env.log[0].hasPrefix("rename /Users/me/Downloads/Orrery.app -> /Users/me/.Trash/"))
    }

    func testHostRestartRequestTakesTheRestartHook() async {
        final class Calls: @unchecked Sendable {
            var all: [String] = []
        }
        let calls = Calls()
        var hooks = MacUiHooks(show: {}, settings: {}, quit: { calls.all.append("quit") })
        MacUi(hooks: hooks).quit(restart: true)
        hooks.restart = { calls.all.append("restart") }
        MacUi(hooks: hooks).quit(restart: true)
        MacUi(hooks: hooks).quit(restart: false)
        for _ in 0..<500 where calls.all.count < 3 { try? await Task.sleep(for: .milliseconds(5)) }
        XCTAssertEqual(calls.all, ["quit", "restart", "quit"])
    }

    func testCancellingTheQuitDisarmsTheRelaunch() {
        _ = NSApplication.shared
        let log = Log()
        let controller = AppController()
        controller.relaunch = intent(log)
        controller.relaunch.arm()
        controller.settleQuit(false)
        XCTAssertFalse(controller.relaunch.armed)
        XCTAssertTrue(log.spawned.isEmpty)
    }
}
