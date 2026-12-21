import XCTest
import AppKit
import SwiftTerm
@testable import OrreryBridge
@testable import FeatureTerminal

@MainActor
final class CommandGateTests: XCTestCase {
    private func facts(shell: Bool = true, live: Bool = true, normal: Bool = true, running: Bool = false, integrated: Bool = true, atPrompt: Bool = true) -> CommandFacts {
        CommandFacts(shell: shell, live: live, normalBuffer: normal, running: running, integrated: integrated, atPrompt: atPrompt)
    }

    private func scanned(_ chunks: [String]) -> ShellPromptScan {
        var s = ShellPromptScan()
        for c in chunks { s.feed(Array(c.utf8)[...]) }
        return s
    }

    func testScanWithoutMarksIsNotIntegrated() {
        let s = scanned(["$ ls\r\n", "\u{1b}]0;title\u{07}", "\u{1b}]7;file:///tmp\u{07}"])
        XCTAssertFalse(s.integrated)
        XCTAssertFalse(s.atPrompt)
    }

    func testScanTracksPromptAndExecuted() {
        XCTAssertTrue(scanned(["\u{1b}]633;A\u{07}$ "]).atPrompt)
        XCTAssertTrue(scanned(["\u{1b}]133;B\u{1b}\\"]).atPrompt)
        let ran = scanned(["\u{1b}]633;A\u{07}$ \u{1b}]633;B\u{07}vim\r\n\u{1b}]633;C\u{07}"])
        XCTAssertTrue(ran.integrated)
        XCTAssertFalse(ran.atPrompt)
        let back = scanned(["\u{1b}]633;C\u{07}out\u{1b}]633;D;0\u{07}\u{1b}]633;A\u{07}"])
        XCTAssertTrue(back.atPrompt)
    }

    func testScanJoinsMarksSplitAcrossChunks() {
        let s = scanned(["x\u{1b}", "]63", "3;", "A\u{07}"])
        XCTAssertTrue(s.integrated)
        XCTAssertTrue(s.atPrompt)
        let c = scanned(["\u{1b}]633;A\u{07}", "\u{1b}]633", ";C\u{07}"])
        XCTAssertFalse(c.atPrompt)
    }

    func testRunGate() {
        XCTAssertNil(CommandGate.run(facts()))
        XCTAssertEqual(CommandGate.run(facts(shell: false)), .notShell)
        XCTAssertEqual(CommandGate.run(facts(live: false)), .unavailable)
        XCTAssertEqual(CommandGate.run(facts(running: true)), .busy)
        XCTAssertEqual(CommandGate.run(facts(normal: false)), .busy)
        XCTAssertEqual(CommandGate.run(facts(integrated: false, atPrompt: false)), .noIntegration)
        XCTAssertEqual(CommandGate.run(facts(atPrompt: false)), .busy)
    }

    func testInsertGate() {
        XCTAssertNil(CommandGate.insert(facts()))
        XCTAssertNil(CommandGate.insert(facts(integrated: false, atPrompt: false)))
        XCTAssertEqual(CommandGate.insert(facts(shell: false)), .notShell)
        XCTAssertEqual(CommandGate.insert(facts(live: false)), .unavailable)
        XCTAssertEqual(CommandGate.insert(facts(running: true)), .busy)
        XCTAssertEqual(CommandGate.insert(facts(normal: false)), .busy)
        XCTAssertEqual(CommandGate.insert(facts(atPrompt: false)), .busy)
    }

    func testPickerFallsBackToInsertOnlyForMultiline() {
        XCTAssertEqual(CmdHistPicker.follow(.ran), .close)
        XCTAssertEqual(CmdHistPicker.follow(.multiline), .insert)
        for r: TerminalRegistry.CommandRun in [.notShell, .busy, .noIntegration, .unavailable] {
            XCTAssertEqual(CmdHistPicker.follow(r), .stay)
        }
    }

    private func liveView(_ plan: HubOpen) async -> (HubTerminalView, FeedHub)? {
        let hub = FeedHub()
        let view = HubTerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        view.start(hub: hub, owner: { nil }, plan: { _ in plan })
        for _ in 0..<100 where view.pane == nil { try? await Task.sleep(for: .milliseconds(20)) }
        hub.cont.withLock { _ = $0?.yield(.ready(id: "p1", pid: 1, cwd: "", replay: false)) }
        for _ in 0..<100 where !view.isLive { try? await Task.sleep(for: .milliseconds(20)) }
        guard view.isLive else {
            XCTFail("pane not live")
            return nil
        }
        view.feeder?.setHidden(false)
        return (view, hub)
    }

    private func push(_ view: HubTerminalView, _ text: String) {
        guard let id = view.feeder?.paneId else { return XCTFail("no hot id") }
        Array(text.utf8).withUnsafeBufferPointer { _ = HotBytes.shared.deliver(id, $0) }
    }

    func testShellRunsOnlyAtIntegratedPrompt() async {
        guard let (view, hub) = await liveView(.shell(cwd: nil)) else { return }
        push(view, "$ ")
        XCTAssertEqual(view.runLine("ls"), .noIntegration)
        push(view, "\u{1b}]633;A\u{07}$ \u{1b}]633;B\u{07}")
        XCTAssertEqual(view.runLine("ls"), .ran)
        push(view, "\u{1b}]633;C\u{07}")
        XCTAssertEqual(view.runLine("ls"), .busy)
        XCTAssertEqual(view.runLine("a\nb"), .multiline)
        XCTAssertEqual(hub.pane.inputs.withLock { $0 }, [Array("ls".utf8) + [13]])
        view.close()
    }

    func testAltBufferBlocksRunAndInsert() async {
        guard let (view, hub) = await liveView(.shell(cwd: nil)) else { return }
        push(view, "\u{1b}]633;A\u{07}$ \u{1b}[?1049h")
        XCTAssertEqual(view.runLine("ls"), .busy)
        XCTAssertEqual(CommandGate.insert(view.commandFacts), .busy)
        XCTAssertTrue(hub.pane.inputs.withLock { $0 }.isEmpty)
        view.close()
    }

    func testAgentPaneNeverTakesCommands() async {
        guard let (view, hub) = await liveView(.agent(preset: "claude", cwd: nil, model: nil)) else { return }
        push(view, "\u{1b}]633;A\u{07}")
        XCTAssertEqual(view.runLine("ls"), .notShell)
        XCTAssertEqual(CommandGate.insert(view.commandFacts), .notShell)
        XCTAssertTrue(hub.pane.inputs.withLock { $0 }.isEmpty)
        view.close()
    }

    func testRegistryRefusesUnknownPane() {
        let registry = TerminalRegistry()
        XCTAssertEqual(registry.insertCommand("ls", tabId: "missing"), .unavailable)
        XCTAssertEqual(registry.runCommand("ls", tabId: "missing"), .unavailable)
    }
}
