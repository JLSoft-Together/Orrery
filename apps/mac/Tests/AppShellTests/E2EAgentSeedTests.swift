@testable import AppShell
import E2EBridge
import FeatureNotify
import XCTest

#if ORRERY_E2E
@MainActor
final class E2EAgentSeedTests: XCTestCase {
    private func sandbox() throws -> (env: [String: String], base: URL) {
        let base = FileManager.default.temporaryDirectory.appendingPathComponent("e2e-agent-\(UUID().uuidString)")
        addTeardownBlock { try? FileManager.default.removeItem(at: base) }
        let data = base.appendingPathComponent("data")
        let bin = base.appendingPathComponent("bin")
        for dir in [data, bin, base.appendingPathComponent("claude-home")] { try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true) }
        try Data("x".utf8).write(to: data.appendingPathComponent(".orrery-e2e-sandbox"))
        let claude = bin.appendingPathComponent("claude")
        try Data("#!/bin/sh\n".utf8).write(to: claude)
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: claude.path)
        return ([
            "CCM_DATA_DIR": data.path, "CLAUDE_CONFIG_DIR": base.appendingPathComponent("claude-home").path,
            E2EAgentSeed.binKey: bin.path, "PATH": "\(bin.path):/usr/bin",
        ], base)
    }

    func testPrepareWritesTheModeInsideTheSandbox() throws {
        let box = try sandbox()
        try E2EAgentSeed.prepare(env: box.env, mode: "waiting")
        let mode = box.base.appendingPathComponent("claude-home").appendingPathComponent(E2EAgentSeed.modeFile)
        XCTAssertEqual(try String(contentsOf: mode, encoding: .utf8), "waiting")
    }

    func testAnAgentSeedNeverStartsWithoutTheStandInFirstOnPath() throws {
        var env = try sandbox().env
        env["PATH"] = "/bin:\(env["PATH"] ?? "")"
        env[E2EAgentSeed.binKey] = "/nonexistent"
        XCTAssertThrowsError(try E2EAgentSeed.standIn(env: env))
        env[E2EAgentSeed.binKey] = nil
        XCTAssertThrowsError(try E2EAgentSeed.standIn(env: env))
    }

    func testAReplyActionIsFoundOnlyOnNoticesThatOfferOne() {
        let plain = CapturedNotice(identifier: "a", actions: [UserNotificationPoster.openAction], info: [:])
        let replies = CapturedNotice(identifier: "b", actions: [NoticePlanner.replyAction], info: [:])
        XCTAssertNil(E2ENotices.action(for: plain))
        XCTAssertEqual(E2ENotices.action(for: replies), NoticePlanner.replyAction)
        XCTAssertEqual(E2ENotices.answer(accepted: false, reason: "pane-closed", tab: "t1")["reason"]?.string, "pane-closed")
    }
}
#endif
