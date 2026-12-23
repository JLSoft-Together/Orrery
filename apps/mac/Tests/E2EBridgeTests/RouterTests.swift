import AppKit
import XCTest
@testable import E2EBridge
import OrreryBridge

@MainActor
final class RouterTests: XCTestCase {
    func run(_ r: E2ERouter, _ name: String, _ args: String = "{}") async -> Result<JSONValue, E2EFailure> {
        do throws(E2EFailure) { return .success(try await r.run(name: name, args: E2EJSON.parse(args)!)) } catch { return .failure(error) }
    }

    func expectCode(_ r: E2ERouter, _ name: String, _ args: String = "{}", _ want: E2ECode, line: UInt = #line) async {
        let got = code(await run(r, name, args))
        XCTAssertEqual(got, want, line: line)
    }

    func code(_ r: Result<JSONValue, E2EFailure>) -> E2ECode? {
        if case .failure(let f) = r { return f.code }
        return nil
    }

    func testTerminalTextSlicesRowsAndKeepsErrors() async throws {
        var hooks = E2EHostHooks()
        hooks.terminalText = { id throws(E2EFailure) -> [String] in
            guard id == "t1" else { throw .notFound("no pane") }
            return ["a", "b", "c"]
        }
        let r = makeRouter(FakeUI(), hooks: hooks)
        let all = try await run(r, "terminal.text", #"{"paneId":"t1"}"#).get()
        XCTAssertEqual(all.array?.compactMap(\.string), ["a", "b", "c"])
        let part = try await run(r, "terminal.text", #"{"paneId":"t1","from":1,"to":99}"#).get()
        XCTAssertEqual(part.array?.compactMap(\.string), ["b", "c"])
        await expectCode(r, "terminal.text", #"{"paneId":"t9"}"#, .notFound)
        await expectCode(r, "terminal.text", "{}", .badArgs)
    }

    func testTreeFindAndText() async throws {
        let r = makeRouter(FakeUI())
        let tree = try await run(r, "tree", #"{"depth":0}"#).get()
        XCTAssertEqual(tree["id"]?.string, "window")
        XCTAssertEqual(tree["children"]?.array?.count, 0)
        let one = try await run(r, "find", #"{"id":"kit.button.save"}"#).get()
        XCTAssertEqual(one["label"]?.string, "Save")
        await expectCode(r, "find", #"{"id":"rail.row.*"}"#, .ambiguous)
        let w1 = try await run(r, "find", #"{"id":"rail.row.*","all":true}"#).get()
        XCTAssertEqual(w1.array?.count, 2)
        await expectCode(r, "find", #"{"id":"zzz"}"#, .notFound)
        let w2 = try await run(r, "text", #"{"id":"rail.row.s-1"}"#).get()
        XCTAssertEqual(w2.string, "alpha")
    }

    func testClickTypeKeyScrollRouteToUI() async throws {
        let ui = FakeUI()
        let r = makeRouter(ui)
        let hit = try await run(r, "click", #"{"id":"kit.button.save","button":"right","count":2,"mods":["Shift"]}"#).get()
        XCTAssertEqual(hit["hit"]?["x"]?.number, 230)
        XCTAssertEqual(hit["hit"]?["y"]?.number, 20)
        _ = try await run(r, "type", #"{"text":"hello"}"#).get()
        _ = try await run(r, "key", #"{"combo":"Cmd+K"}"#).get()
        let off = try await run(r, "scroll", #"{"id":"rail.row.s-1","dy":40}"#).get()
        XCTAssertEqual(off["offset"]?.number, 40)
        XCTAssertEqual(ui.log, ["click:kit.button.save:right:2:Shift", "type:hello", "key:Cmd+K", "scroll:rail.row.s-1:40.0:"])
    }

    func testActionableErrors() async {
        let r = makeRouter(FakeUI())
        let disabled = await run(r, "click", #"{"id":"kit.button.off"}"#)
        let offscreen = await run(r, "click", #"{"id":"kit.chip.hidden"}"#)
        let missing = await run(r, "click", "{}")
        XCTAssertEqual(code(disabled), .disabled)
        XCTAssertEqual(code(offscreen), .offscreen)
        XCTAssertEqual(code(missing), .badArgs)
        await expectCode(r, "type", "{}", .badArgs)
        await expectCode(r, "key", #"{"combo":"Cmd+Nope"}"#, .badArgs)
    }

    func testAgentPaneInputIsForbidden() async {
        let ui = FakeUI()
        ui.agent = true
        let r = makeRouter(ui)
        await expectCode(r, "type", #"{"text":"x"}"#, .forbidden)
        XCTAssertTrue(r.targetsAgentPane())
    }

    func testOsKeyIsUnsupportedAndUnknownCommands() async {
        let r = makeRouter(FakeUI())
        await expectCode(r, "key", #"{"combo":"A","os":true}"#, .unsupported)
        await expectCode(r, "ime.replay", "{}", .unsupported)
        await expectCode(r, "terminal.text", "{}", .unsupported)
        await expectCode(r, "vm", #"{"slice":"page"}"#, .unsupported)
        await expectCode(r, "seed", #"{"fixture":"monitor"}"#, .unsupported)
        await expectCode(r, "status-item", #"{"op":"read"}"#, .unsupported)
        await expectCode(r, "app", #"{"op":"lag"}"#, .unsupported)
        await expectCode(r, "app", #"{"op":"explode"}"#, .badArgs)
    }

    func testWaitForConditions() async throws {
        let ui = FakeUI()
        let r = makeRouter(ui)
        let ok = try await run(r, "waitFor", #"{"cond":{"id":"kit.button.save","visible":true},"timeoutMs":500}"#).get()
        XCTAssertNotNil(ok["elapsedMs"]?.number)
        let timeout = await run(r, "waitFor", #"{"cond":{"id":"never","visible":true},"timeoutMs":60}"#)
        XCTAssertEqual(code(timeout), .timeout)
        if case .failure(let f) = timeout { XCTAssertEqual(f.timeoutMs, 60) }
        _ = try await run(r, "waitFor", #"{"cond":{"idle":20},"timeoutMs":1000}"#).get()
        _ = try await run(r, "waitFor", #"{"cond":{"metric":"rssPrivate","op":">","value":10},"timeoutMs":200}"#).get()
        await expectCode(r, "waitFor", #"{"cond":{"metric":"nope","op":">","value":1},"timeoutMs":50}"#, .badArgs)
    }

    func testWaitForIdleSeesChanges() async throws {
        let ui = FakeUI()
        let r = makeRouter(ui)
        let changer = Task { @MainActor in
            for i in 0..<30 {
                ui.root.children[0].label = "tick\(i)"
                try? await Task.sleep(nanoseconds: 3_000_000)
            }
        }
        let t0 = Date()
        _ = try await run(r, "waitFor", #"{"cond":{"idle":40},"timeoutMs":2000}"#).get()
        await changer.value
        XCTAssertGreaterThan(Date().timeIntervalSince(t0), 0.07)
    }

    func testAppWindowScreenshotMetrics() async throws {
        let ui = FakeUI()
        let r = makeRouter(ui)
        _ = try await run(r, "app", #"{"op":"quit","ms":5}"#).get()
        _ = try await run(r, "window", #"{"op":"resize","w":800,"h":600}"#).get()
        let shot = try await run(r, "screenshot", #"{"target":"window","name":"a"}"#).get()
        XCTAssertEqual(shot["path"]?.string, "/tmp/a.png")
        let m = try await run(r, "metrics", #"{"window":500}"#).get()
        XCTAssertEqual(m["rssPrivate"]?.number, 1000)
        XCTAssertEqual(m["handles"]?.number, 4)
        XCTAssertNotNil(m["frames"]?["p99"])
        XCTAssertEqual(ui.log, ["quit:5", "window:resize", "shot:a"])
    }

    func testHooksAreUsed() async throws {
        var hooks = E2EHostHooks()
        hooks.vm = { slice throws(E2EFailure) in
            if slice == "page" { return .obj(["page": .string("workspace")]) }
            throw .badArgs("unknown slice")
        }
        hooks.statusRead = { () throws(E2EFailure) in .obj(["title": .string("t"), "items": .array([]), "badge": .number(2)]) }
        hooks.statusClick = { id throws(E2EFailure) in .obj(["clicked": .string(id)]) }
        let r = makeRouter(FakeUI(), hooks: hooks)
        let w3 = try await run(r, "vm", #"{"slice":"page"}"#).get()
        XCTAssertEqual(w3["page"]?.string, "workspace")
        await expectCode(r, "vm", #"{"slice":"x"}"#, .badArgs)
        let w4 = try await run(r, "status-item", #"{"op":"read"}"#).get()
        XCTAssertEqual(w4["badge"]?.number, 2)
        let w5 = try await run(r, "status-item", #"{"op":"click","id":"quit"}"#).get()
        XCTAssertEqual(w5["clicked"]?.string, "quit")
        await expectCode(r, "status-item", #"{"op":"hover"}"#, .badArgs)
    }
}
