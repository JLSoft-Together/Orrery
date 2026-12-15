import XCTest
import OrreryBridge
@testable import FeatureLaunch

@MainActor
final class NewSessionModelTests: XCTestCase {
    func machines() -> [LaunchMachine] {
        let local = MachineInfo(id: MachineInfo.localId, name: "Local Mac", link: .local, reach: .online)
        let peers = SampleData.peers().map(\.info)
        var chat = peers[0]
        chat.id = "chat-box"
        chat.role = .chat
        return [
            LaunchMachine(info: local, sessionCount: 4, projects: [LaunchProject(path: "/w/orrery", name: "orrery"), LaunchProject(path: "/w/app", name: "app")]),
            LaunchMachine(info: peers[0], sessionCount: 4, projects: [LaunchProject(path: "/m/photo", name: "photo")]),
            LaunchMachine(info: peers[1], sessionCount: 1, projects: []),
            LaunchMachine(info: chat, sessionCount: 0, projects: []),
        ]
    }

    func defaults() -> UserDefaults {
        UserDefaults(suiteName: "launch-\(UUID().uuidString)")!
    }

    func testDefaultsToLocalTerminalClaude() {
        let m = NewSessionModel(machines: machines(), preferredProject: "/w/app", defaults: defaults())
        XCTAssertEqual(m.machineId, MachineInfo.localId)
        XCTAssertEqual(m.projectPath, "/w/app")
        XCTAssertEqual(m.agent, .claude)
        XCTAssertEqual(m.request(), LaunchRequest(machine: MachineInfo.localId, cwd: "/w/app", agent: .claude))
    }

    func testMachinePickerRespectsReachAndRole() {
        let m = NewSessionModel(machines: machines(), defaults: defaults())
        m.select(machine: "win-pc")
        XCTAssertEqual(m.machineId, MachineInfo.localId)
        m.select(machine: "chat-box")
        XCTAssertEqual(m.machineId, MachineInfo.localId)
        XCTAssertEqual(m.block(for: m.machines[2]), .offline)
        XCTAssertEqual(m.block(for: m.machines[3]), .role)
        m.select(machine: "mac-mini")
        XCTAssertEqual(m.machineId, "mac-mini")
        XCTAssertEqual(m.projectPath, "/m/photo")
        XCTAssertEqual(m.block, .remote)
        XCTAssertNil(m.request())
    }

    func testAgentChoicePersists() {
        let d = defaults()
        let m = NewSessionModel(machines: machines(), defaults: d)
        m.agent = .codex
        XCTAssertEqual(NewSessionModel(machines: machines(), defaults: d).agent, .codex)
        XCTAssertEqual(LaunchAgent.codex.command, "codex")
        XCTAssertNil(LaunchAgent.shell.command)
    }
}
