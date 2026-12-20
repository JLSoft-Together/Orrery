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
        XCTAssertEqual(m.request(), LaunchRequest(machine: MachineInfo.localId, cwd: "/w/app", agent: .claude, model: .cliDefault, project: "/w/app"))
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

    func testModelPickerCyclesAndPersistsPerAgent() {
        let d = defaults()
        let m = NewSessionModel(machines: machines(), defaults: d)
        XCTAssertEqual(m.model, .cliDefault)
        m.cycleModel()
        XCTAssertEqual(m.model, LaunchModel("opus"))
        XCTAssertEqual(m.request()?.command, "claude --model opus")
        m.agent = .codex
        XCTAssertEqual(m.model, .cliDefault)
        m.model = LaunchModel("gpt-5")
        XCTAssertEqual(m.request()?.command, "codex -m gpt-5")
        m.agent = .shell
        XCTAssertNil(m.model)
        m.cycleModel()
        XCTAssertNil(m.request()?.command)
        let again = NewSessionModel(machines: machines(), defaults: d)
        XCTAssertEqual(again.agent, .shell)
        again.agent = .claude
        XCTAssertEqual(again.model, LaunchModel("opus"))
        again.agent = .codex
        XCTAssertEqual(again.model, LaunchModel("gpt-5"))
        for _ in 0..<LaunchAgent.codex.models.count { again.cycleModel() }
        XCTAssertEqual(again.model, LaunchModel("gpt-5"))
    }
}
