import XCTest
@preconcurrency import OrreryFFI
@testable import OrreryBridge

final class CoreIpcInstallTests: XCTestCase {
    func testAttachInstallsThePreviewGateSoGitChannelsAreNotRefused() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-mac-ipc-\(ProcessInfo.processInfo.processIdentifier)")
        try? FileManager.default.removeItem(at: dir)
        try FileManager.default.createDirectory(at: dir.appendingPathComponent("repo"), withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        CoreEnv.apply([
            "CCM_DATA_DIR": dir.path, "CCM_PORT": String(Int.random(in: 47100...47900)),
            "CCM_CODEX": "0", "CCM_DEEPSEEK": "0", "CCM_VERIFY_PROCESSES": "0",
        ])
        let host = try await CoreHost.prepare(version: "9.9.9", args: [])
        defer { host.shutdown() }
        let args = "[\"\(dir.appendingPathComponent("repo").path)\"]"
        XCTAssertThrowsError(try host.handle.ipcDispatch(page: "main", channel: "ccm:changes-watch", argsJson: args)) { error in
            XCTAssertTrue("\(error)".contains("preview gate not ready"), "\(error)")
        }
        host.attach(ui: MacUi(hooks: MacUiHooks(show: {}, settings: {}, quit: {})), fx: MacEffects(hooks: MacUiHooks(show: {}, settings: {}, quit: {})))
        do {
            _ = try host.handle.ipcDispatch(page: "main", channel: "ccm:changes-watch", argsJson: args)
        } catch {
            XCTAssertFalse("\(error)".contains("preview gate not ready"), "\(error)")
        }
    }
}
