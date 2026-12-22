import XCTest
import Synchronization
@testable import OrreryBridge
@testable import FeatureGit

private final class TurnChannels: Channels, @unchecked Sendable {
    private let state = Mutex<(state: JSONValue, held: CheckedContinuation<Result<JSONValue, ChannelError>, Never>?, hold: Bool)>((.null, nil, false))

    init(_ cpState: JSONValue, hold: Bool = false) { state.withLock { $0 = (cpState, nil, hold) } }

    var holding: Bool { state.withLock { $0.held != nil } }

    func release(_ value: JSONValue) {
        let waiting = state.withLock { s -> CheckedContinuation<Result<JSONValue, ChannelError>, Never>? in
            defer { s.held = nil }
            return s.held
        }
        waiting?.resume(returning: .success(value))
    }

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        guard channel == "ccm:cp-state" else { return .success(.object(["ok": .bool(true), "files": .array([])])) }
        return await withCheckedContinuation { c in
            let now = state.withLock { s -> JSONValue? in
                if s.hold {
                    s.held = c
                    return nil
                }
                return s.state
            }
            if let now { c.resume(returning: .success(now)) }
        }
    }
}

@MainActor
final class TurnReviewTests: XCTestCase {
    private func cpState(_ labels: [String]) -> JSONValue {
        .object([
            "ok": .bool(true), "root": .string("/r"), "on": .bool(true),
            "list": .array(labels.enumerated().map { .object(["id": .string("c\($0.offset)"), "at": .number(Double(9000 - $0.offset)), "label": .string($0.element)]) }),
        ])
    }

    private func model(_ labels: [String], prefer: String?) async -> CheckpointModel {
        let m = CheckpointModel(core: CoreRepo(channels: TurnChannels(cpState(labels)), cwd: "/r"))
        m.prefer = prefer
        await m.load()
        return m
    }

    func testOpensTheNewestTurnOfTheSession() async {
        let m = await model(["after@other:x", "before@other:x", "after@me:y", "before@me:y"], prefer: "me")
        XCTAssertEqual(m.picked, "c2")
        XCTAssertEqual(m.scope, .turn)
        XCTAssertFalse(m.foreign)
    }

    func testRunningTurnShowsChangesSinceTheStart() async {
        let m = await model(["before@me:y"], prefer: "me")
        XCTAssertEqual(m.picked, "c0")
        XCTAssertEqual(m.scope, .since)
    }

    func testSaysWhenTheSessionHasNoCheckpoint() async {
        let m = await model(["after@other:x", "before@other:x"], prefer: "me")
        XCTAssertEqual(m.picked, "c0")
        XCTAssertTrue(m.foreign)
        let empty = await model([], prefer: "me")
        XCTAssertFalse(empty.foreign)
        let toolbar = await model(["after@other:x", "before@other:x"], prefer: nil)
        XCTAssertFalse(toolbar.foreign)
        XCTAssertEqual(toolbar.scope, .since)
    }

    func testReplyAfterClosingIsDropped() async {
        let channels = TurnChannels(.null, hold: true)
        let m = CheckpointModel(core: CoreRepo(channels: channels, cwd: "/r"))
        let task = Task { await m.load() }
        while !channels.holding { await Task.yield() }
        m.close()
        channels.release(cpState(["after@me:y"]))
        await task.value
        XCTAssertTrue(m.list.isEmpty)
        XCTAssertNil(m.picked)
    }

    private let mask: (String) -> String = { $0.replacingOccurrences(of: "hunter2", with: "****") }

    func testDiffTextIsMaskedLineByLineWithoutLosingLines() {
        let patch = "@@ -1,4 +1,4 @@\n-pass = hunter2\n+key = AIzaAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\n+-----BEGIN RSA PRIVATE KEY-----\n+MIIEsecretbody\n+-----END RSA PRIVATE KEY-----\n plain"
        let out = DiffMask.patch(patch, mask)
        XCTAssertEqual(out.components(separatedBy: "\n").count, patch.components(separatedBy: "\n").count)
        XCTAssertFalse(out.contains("hunter2"))
        XCTAssertFalse(out.contains("AIzaAAAA"))
        XCTAssertFalse(out.contains("MIIEsecretbody"))
        XCTAssertTrue(out.hasPrefix("@@ -1,4 +1,4 @@\n-"))
        XCTAssertTrue(out.hasSuffix("\n plain"))
    }

    func testMaskedHunkViewKeepsThePatchThatGetsReverted() {
        let patch = DiffPatch.parse("--- a/x\n+++ b/x\n@@ -1 +1 @@\n-a\n+hunter2\n")
        let shown = CheckpointBody.lines(patch, mask: mask)
        XCTAssertFalse(shown.contains { $0.text.contains("hunter2") })
        XCTAssertEqual(patch.patch(hunk: 0)?.contains("hunter2"), true)
    }
}
