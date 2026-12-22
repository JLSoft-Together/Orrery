import Foundation
import OrreryBridge
import OrreryUI
import FeatureWorkspace
import FeatureAgentTools

extension AppModel {
    func performTool(_ command: CommandId) {
        switch command {
        case .gitLog: openTool(.log, cwd: toolCwd)
        case .run: show(.run)
        case .devices: show(.devices)
        case .disk: show(.disk)
        case .history: show(.history)
        case .planBoard: openPlanBoard()
        case .agentTools: openAgentTools()
        case .devTools: overlay = .devTools(DevToolsModel())
        case .prompts: overlay = .prompts
        case .queue: openQueue()
        case .zoomIn: theme.applyZoom(.zoomIn)
        case .zoomOut: theme.applyZoom(.zoomOut)
        case .zoomReset: theme.applyZoom(.reset)
        case .answerNext: jumpToNextAnswerable()
        case .paneZoom, .dimInactive, .focusLeft, .focusRight, .focusUp, .focusDown, .swapLeft, .swapRight, .swapUp, .swapDown: performPane(command)
        default: performShell(command)
        }
    }

    func openPlanBoard() {
        guard let cwd = toolCwd else { return }
        if planBoard?.root != cwd { planBoard = PlanBoardModel(root: cwd) }
        overlay = .planBoard
    }

    func openQueue() {
        guard let tab = workspace.focusedTab, tab.session != nil || tab.source == .shell else { return }
        overlay = .queue(tab.id)
    }
}
