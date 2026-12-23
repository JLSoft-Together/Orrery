import SwiftUI
import OrreryBridge
import FeatureRun

struct LatestPaneInput: PaneInput {
    let current: @MainActor @Sendable () -> any PaneInput

    func insert(_ text: String, into target: PaneTarget) async -> PaneInputResult {
        await current().insert(text, into: target)
    }
}

extension AppModel {
    func wireDevicesPanel() {
        let model = devices
        wireAccounts()
        wireShare()
        settings.devicesPanel = { AnyView(DevicesPanel(model: model, embedded: true)) }
        model.onConnectPhone = { [weak self] in self?.openConnectSheet(.pairPhone) }
        settings.onPairDevice = { [weak self] in
            self?.closeSettings()
            self?.perform(.devices)
            self?.devices.addOpen = true
        }
        model.onTool = { [weak self] tool, row in
            guard let self, self.overlay == nil, let session = self.devices.makeToolSession(tool, row) else { return }
            self.overlay = .deviceTool(session)
        }
        model.paste = DeviceAgentPaste(
            targets: { [weak self] in self?.agentPasteTargets() ?? [] },
            input: LatestPaneInput(current: { [weak self] in self?.paneInput ?? LoggingPaneInput() })
        )
    }

    func agentPasteTargets() -> [AgentTarget] {
        workspace.layout.allTabs.compactMap { tab in
            guard tab.source == .shell, let cmd = tab.command, AgentCommand.isAgent(cmd) else { return nil }
            return AgentTarget(id: "tab:\(tab.id)", title: tab.title, target: .tab(tab.id))
        }
    }
}
