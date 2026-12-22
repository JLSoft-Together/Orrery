import SwiftUI
import OrreryBridge
import OrreryUI
import FeatureDisk
import FeatureRun
import FeatureAgentTools
import FeatureTerminal

struct ToolPages: View {
    let app: AppModel

    var body: some View {
        switch app.page {
        case .run: RunView(model: app.run, actions: RunActions(paste: { app.pasteFocused($0) }, openFile: { app.openProblem($0, line: $1) }, canPaste: { app.workspace.focusedTab != nil }))
        case .devices: DevicesView(model: app.devices)
        case .disk: DiskView(model: app.disk)
        case .history: HistoryView(model: app.history, usage: { app.monitor.state.usage }).onAppear { app.refreshHistory() }
        default: EmptyView()
        }
    }
}

struct ToolOverlays: View {
    let app: AppModel

    var body: some View {
        switch app.overlay {
        case .planBoard:
            if let m = app.planBoard {
                PlanBoardDialog(model: m) { app.overlay = nil }
            }
        case .agentTools:
            if let m = app.agentTools {
                AgentToolsDialog(model: m, prompts: app.prompts) { app.overlay = nil }
            }
        case .prompts:
            PromptPickerDialog(store: app.prompts, vars: app.promptVars, insert: { app.pasteFocused($0) }, dismiss: { app.overlay = nil })
        case .queue(let id):
            QueueDialog(store: app.queues, paneKey: id, title: app.workspace.layout.allTabs.first { $0.id == id }?.title ?? "", fill: { app.pasteInto(tabId: id, $0) }, dismiss: { app.overlay = nil })
        case .cmdHistory(let id):
            CmdHistPicker(model: app.cmdHistModel(for: id), insert: { app.insertHistory(tabId: id, $0) }, run: { app.runHistory(tabId: id, $0) }, dismiss: { app.overlay = nil })
        case .secretGuard:
            SecretGuardDialog(hits: app.secretHits, unstage: { app.unstageSecret($0) }, cancel: { app.finishSecret(false) }, proceed: { app.finishSecret(true) })
        default:
            EmptyView()
        }
    }
}
