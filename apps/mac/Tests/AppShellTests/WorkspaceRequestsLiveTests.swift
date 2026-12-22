import AppKit
import FeatureTerminal
import FeatureWorkspace
@testable import OrreryBridge
@preconcurrency import OrreryFFI
import OrreryUI
import XCTest
@testable import Router

@MainActor
final class WorkspaceRequestsLiveTests: XCTestCase {
    private func wait(_ what: String, seconds: Int = 20, _ ok: () -> Bool) async -> Bool {
        for _ in 0..<(seconds * 50) where !ok() { try? await Task.sleep(nanoseconds: 20_000_000) }
        let done = ok()
        XCTAssertTrue(done, what)
        return done
    }

    private func reply(_ path: String) -> String? {
        guard let data = FileManager.default.contents(atPath: path), let top = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let result = top["result"] as? [String: Any], let content = result["content"] as? [[String: Any]]
        else { return nil }
        return content.first?["text"] as? String
    }

    func testAnAgentOpensAndClosesARealPaneThroughMcp() async throws {
        let base = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-mac-n7-\(UUID().uuidString.prefix(8))").resolvingSymlinksInPath()
        try FileManager.default.createDirectory(at: base.appendingPathComponent("claude/projects"), withIntermediateDirectories: true)
        CoreEnv.apply([
            "CCM_DATA_DIR": base.path, "CCM_PORT": String(FreePort.next()), "CLAUDE_CONFIG_DIR": base.appendingPathComponent("claude").path,
            "CCM_CODEX": "0", "CCM_VERIFY_PROCESSES": "0",
        ])
        let host = try await CoreHost.prepare(version: "9.9.9", args: [])
        defer {
            host.shutdown()
            try? FileManager.default.removeItem(at: base)
        }
        let suite = "ws.requests.live"
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        let slot = CoreSlot()
        let app = AppModel(monitor: MonitorStore(source: FfiCoreSource(slot: slot)), theme: ThemeStore(defaults: d), defaults: d)
        app.useHub(FfiTerminalHub(slot: slot))
        app.paneWake = FfiPaneWake(slot: slot)
        let handle = host.handle
        app.paneRequests.take = { FfiPaneRequests(handle: handle).take() }
        var hooks = MacUiHooks(show: {}, settings: {}, quit: {})
        hooks.badge = { _, _ in }
        hooks.attention = { _ in }
        hooks.workspaceChanged = { [weak app] _ in app?.drainPaneRequests() }
        hooks.revealPane = { [weak app] key, _ in app?.revealCorePane(key) }
        host.attach(ui: MacUi(hooks: hooks), fx: MacEffects(hooks: hooks))
        try host.boot()
        await slot.set(host)
        _ = NSApplication.shared
        app.monitor.start()
        app.wireAppHooks()
        app.startCore()
        defer {
            app.terminals.closeAll()
            app.stopCore()
        }
        app.drainPaneRequests()

        let mine = app.workspace.layout.openShell(title: "caller", cwd: base.path)
        _ = app.terminals.view(for: mine, cwd: base.path, palette: app.theme.terminalPalette)
        guard await wait("caller pane", { app.terminals.paneId(mine) != nil }) else { return }
        app.pushCoreContexts()
        try? await Task.sleep(nanoseconds: 1_500_000_000)
        let caller = app.terminals.paneId(mine)!
        let hub = FfiTerminalHub(slot: slot)

        func call(_ name: String, _ args: [String: Any], _ out: String) async throws {
            let body = try JSONSerialization.data(withJSONObject: ["jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": ["name": name, "arguments": args]])
            try body.write(to: base.appendingPathComponent(out + ".in"))
            let line = "curl -s -m 30 -H \"Authorization: Bearer $ORRERY_TOKEN\" -H 'Content-Type: application/json' --data-binary @\(base.path)/\(out).in \"$ORRERY_API/mcp\" -o \(base.path)/\(out).tmp; mv \(base.path)/\(out).tmp \(base.path)/\(out)\n"
            _ = await hub.sendKeys(owner: caller, bytes: Array(line.utf8))
        }

        try await call("open_session", ["agent": "shell", "cwd": base.path], "open.json")
        guard await wait("open_session reply", seconds: 40, { self.reply(base.path + "/open.json") != nil }) else { return }
        let opened = reply(base.path + "/open.json")!
        let paneId = try XCTUnwrap(opened.firstMatch(of: /Pane id: ([0-9a-f-]{36})/).map { String($0.1) }, opened)
        XCTAssertEqual(app.workspace.layout.allTabs.count, 2)
        XCTAssertEqual(app.workspace.layout.focusedTab?.id, mine)
        let tab = try XCTUnwrap(app.tab(core: paneId))
        XCTAssertNotNil(tab.coreKey)
        XCTAssertEqual(tab.cwd.map { URL(fileURLWithPath: $0).resolvingSymlinksInPath().path }, base.path)

        try? await Task.sleep(nanoseconds: 1_500_000_000)
        try await call("close_session", ["session": paneId], "close.json")
        guard await wait("close_session reply", seconds: 40, { self.reply(base.path + "/close.json") != nil }) else { return }
        _ = await wait("tab closed: \(reply(base.path + "/close.json") ?? "")", { app.workspace.layout.allTabs.count == 1 })
        XCTAssertEqual(app.workspace.layout.focusedTab?.id, mine)
    }
}
