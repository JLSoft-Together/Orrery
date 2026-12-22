import XCTest
import Synchronization
@testable import OrreryBridge
import OrreryUI
@testable import FeatureGit

final class RemoteFake: Channels, @unchecked Sendable {
    typealias Reply = @Sendable (String, JSONValue) -> JSONValue
    typealias Held = (channel: String, req: JSONValue, resume: CheckedContinuation<Result<JSONValue, ChannelError>, Never>)
    private let state: Mutex<(reply: Reply, hold: @Sendable (String, JSONValue) -> Bool, waiting: [Held], log: [(String, JSONValue)])>

    init(_ reply: @escaping Reply) {
        state = Mutex((reply, { _, _ in false }, [], []))
    }

    func hold(_ match: @escaping @Sendable (String, JSONValue) -> Bool) { state.withLock { $0.hold = match } }
    func answerWith(_ reply: @escaping Reply) { state.withLock { $0.reply = reply } }
    var log: [(String, JSONValue)] { state.withLock { $0.log } }
    func requests(_ channel: String, op: String? = nil) -> [JSONValue] {
        log.filter { $0.0 == channel && (op == nil || $0.1["op"]?.string == op) }.map(\.1)
    }
    var held: Int { state.withLock { $0.waiting.count } }

    func release(_ value: JSONValue) {
        let found = state.withLock { s in s.waiting.isEmpty ? nil : s.waiting.removeFirst() }
        found?.resume.resume(returning: .success(value))
    }

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        let req = args.first ?? .null
        return await withCheckedContinuation { c in
            let now = state.withLock { s -> JSONValue? in
                s.log.append((channel, req))
                if s.hold(channel, req) {
                    s.waiting.append((channel, req, c))
                    return nil
                }
                return s.reply(channel, req)
            }
            if let now { c.resume(returning: .success(now)) }
        }
    }
}

@MainActor
func waitFor(_ what: String = "condition", file: StaticString = #filePath, line: UInt = #line, _ ok: () -> Bool) async {
    for _ in 0..<1000 where !ok() { try? await Task.sleep(for: .milliseconds(5)) }
    XCTAssertTrue(ok(), what, file: file, line: line)
}

@MainActor
final class RemoteTests: XCTestCase {
    private nonisolated static func pr(_ number: Int = 7, state: String = "open", mergeable: JSONValue = .bool(true), sha: String = "aaaa1111") -> JSONValue {
        .object([
            "number": .number(Double(number)), "title": .string("Add x"), "url": .string("https://github.com/o/r/pull/7"), "state": .string(state),
            "draft": .bool(false), "head": .string("feat/x"), "headSha": .string(sha), "base": .string("main"), "mergeable": mergeable,
        ])
    }

    private nonisolated static func ci(_ state: String, sha: String = "aaaa1111") -> JSONValue {
        .object([
            "ok": .bool(true), "state": .string(state), "sha": .string(sha),
            "runs": .array([.object(["name": .string("build"), "state": .string(state), "url": .string("http://plain.example"), "jobId": .number(5)])]),
        ])
    }

    private nonisolated static func fail(_ code: String, _ detail: String? = nil) -> JSONValue {
        var o: [String: JSONValue] = ["ok": .bool(false), "error": .string(code)]
        if let detail { o["detail"] = .string(detail) }
        return .object(o)
    }

    private nonisolated static func standard(_ channel: String, _ req: JSONValue) -> JSONValue {
        switch (channel, req["op"]?.string) {
        case ("ccm:gh-pr", "find"): .object(["ok": .bool(true), "pr": pr()])
        case ("ccm:gh-ci", "status"): ci("pending")
        default: .object(["ok": .bool(true)])
        }
    }

    private func loaded(_ fake: RemoteFake, root: String = "/r", branch: String = "feat/x") async -> RemoteModel {
        let model = RemoteModel(channels: fake)
        model.setRepo(root: root, branch: branch)
        await waitFor("pr loaded") { model.pr.value != nil || model.pr.error != nil }
        return model
    }

    func testFindThenCiAndWatchWhilePendingThenEventReloads() async {
        let fake = RemoteFake(Self.standard)
        let model = await loaded(fake)
        await waitFor { model.ci.value?.state == .pending && !fake.requests("ccm:gh-ci", op: "watch").isEmpty }
        XCTAssertNil(model.ci.value?.runs.first?.url)
        fake.answerWith { c, r in c == "ccm:gh-ci" && r["op"]?.string == "status" ? Self.ci("failure") : Self.standard(c, r) }
        let other = ChannelEvent(name: ChannelEventBridge.githubEvent, payload: .object(["type": .string("ci.done"), "root": .string("/other"), "branch": .string("feat/x"), "state": .string("failure")]))
        model.receive(other)
        XCTAssertEqual(model.ci.value?.state, .pending)
        model.receive(ChannelEvent(name: ChannelEventBridge.githubEvent, payload: .object(["type": .string("ci.done"), "root": .string("/r/"), "branch": .string("feat/x"), "sha": .string("aaaa1111"), "state": .string("failure")])))
        await waitFor { model.ci.value?.state == .failure }
    }

    func testLeavingTheRepoStopsWatchingCi() async {
        let fake = RemoteFake(Self.standard)
        let model = await loaded(fake)
        await waitFor { !fake.requests("ccm:gh-ci", op: "watch").isEmpty }
        model.setRepo(root: nil, branch: nil)
        await waitFor { !fake.requests("ccm:gh-ci", op: "unwatch").isEmpty }
        XCTAssertEqual(model.ci, .idle)
        XCTAssertEqual(model.pr, .idle)
    }

    func testMergeGateAndMergeRejected() async {
        XCTAssertEqual(MergeGate(PullRequest.parse(Self.pr(mergeable: .null))!), .checking)
        XCTAssertEqual(MergeGate(PullRequest.parse(Self.pr(mergeable: .bool(false)))!), .conflicts)
        XCTAssertEqual(MergeGate(PullRequest.parse(Self.pr(state: "closed"))!), .closed)
        let fake = RemoteFake(Self.standard)
        let model = await loaded(fake)
        model.mask = { $0.replacingOccurrences(of: "SECRET", with: "***") }
        fake.answerWith { c, r in r["op"]?.string == "merge" ? Self.fail("gh.notMergeable", "SECRET blocked") : Self.standard(c, r) }
        await model.merge()
        XCTAssertEqual(model.note?.error, true)
        XCTAssertEqual(model.note?.text, L.s("m3.err.notMergeable") + " *** blocked")
        let sent = fake.requests("ccm:gh-pr", op: "merge").first
        XCTAssertEqual(sent?["sha"]?.string, "aaaa1111")
        XCTAssertEqual(sent?["method"]?.string, "squash")
        XCTAssertEqual(sent?["head"]?.string, "feat/x")
        XCTAssertEqual(sent?["base"]?.string, "main")
        fake.answerWith { c, r in r["op"]?.string == "merge" ? Self.fail("cancelled") : Self.standard(c, r) }
        await model.merge()
        XCTAssertNil(model.note)
        XCTAssertFalse(model.merging)
    }

    func testCreatePrefillsAndKeepsTheFormOnError() async {
        let fake = RemoteFake { c, r in
            switch r["op"]?.string {
            case "find": .object(["ok": .bool(true), "pr": .null])
            case "base": .object(["ok": .bool(true), "default": .string("main"), "branches": .array([.string("feat/add-login"), .string("dev")])])
            case "create": Self.fail("gh.invalid", "A pull request already exists")
            default: .object(["ok": .bool(true)])
            }
        }
        let model = await loaded(fake, branch: "feat/add-login")
        await model.openCreate()
        XCTAssertEqual(model.form?.title, "Add login")
        XCTAssertEqual(model.form?.base, "main")
        XCTAssertEqual(model.form?.bases.value?.choices(head: "feat/add-login"), ["main", "dev"])
        model.form?.body = "why"
        await model.create()
        XCTAssertEqual(model.form?.creating, false)
        XCTAssertEqual(model.form?.body, "why")
        XCTAssertEqual(model.form?.error?.code, "gh.invalid")
        XCTAssertEqual(fake.requests("ccm:gh-pr", op: "create").count, 1)
        fake.answerWith { c, r in r["op"]?.string == "create" ? .object(["ok": .bool(true), "pr": Self.pr(9)]) : Self.standard(c, r) }
        await model.create()
        XCTAssertNil(model.form)
        XCTAssertEqual(model.current?.number, 9)
    }

    func testLateRepliesForTheOldRepoAreDropped() async {
        let fake = RemoteFake(Self.standard)
        fake.hold { c, r in c == "ccm:gh-pr" && r["root"]?.string == "/old" }
        let model = RemoteModel(channels: fake)
        model.setRepo(root: "/old", branch: "feat/x")
        await waitFor { fake.held == 1 }
        fake.answerWith { c, r in c == "ccm:gh-pr" ? .object(["ok": .bool(true), "pr": .null]) : Self.standard(c, r) }
        model.setRepo(root: "/new", branch: "main")
        await waitFor { model.pr == .ready(nil) }
        fake.release(.object(["ok": .bool(true), "pr": Self.pr(1)]))
        try? await Task.sleep(for: .milliseconds(30))
        XCTAssertEqual(model.pr, .ready(nil))
        fake.hold { c, _ in c == "ccm:gh-issues" }
        let stale = Task { await model.loadIssues() }
        await waitFor { fake.held == 1 }
        model.setRepo(root: "/third", branch: "main")
        fake.release(.object(["ok": .bool(true), "issues": .array([.object(["number": .number(1), "title": .string("old")])])]))
        await stale.value
        XCTAssertEqual(model.issues, .idle)
    }

    func testIssuesAndJobLogAreMasked() async {
        let fake = RemoteFake { c, r in
            switch (c, r["op"]?.string) {
            case ("ccm:gh-issues", "list"): .object(["ok": .bool(true), "issues": .array([.object(["number": .number(3), "title": .string("Crash"), "labels": .array([.string("bug")])])])])
            case ("ccm:gh-issues", "view"): .object(["ok": .bool(true), "issue": .object(["number": .number(3), "title": .string("Crash"), "body": .string("steps"), "cut": .bool(true)])])
            case ("ccm:gh-ci", "log"): .object(["ok": .bool(true), "cut": .bool(false), "lines": .array((0..<250).map { .string("SECRET \($0)") })])
            default: Self.standard(c, r)
            }
        }
        let model = await loaded(fake)
        await model.open(.issues)
        XCTAssertEqual(model.issues.value?.map(\.number), [3])
        await model.openIssue(3)
        XCTAssertEqual(model.issue.value?.cut, true)
        model.mask = { $0.replacingOccurrences(of: "SECRET", with: "***") }
        await model.openLog(CiRun(name: "build", state: .failure, url: nil, jobId: 5))
        XCTAssertEqual(model.log.value?.lines.count, 200)
        XCTAssertEqual(model.log.value?.lines.first, "*** 50")
        XCTAssertEqual(model.log.value?.cut, true)
        var opened: [URL] = []
        model.openWeb = { opened.append($0) }
        model.web("file:///etc/passwd")
        model.web("https://github.com/o/r")
        XCTAssertEqual(opened.map(\.absoluteString), ["https://github.com/o/r"])
    }
}
