import Foundation
import OrreryBridge
import OrreryUI
import FeatureWorkspace

extension AppModel {
    func performPane(_ command: CommandId) {
        page = .workspace
        switch command {
        case .paneZoom: workspace.toggleZoom()
        case .dimInactive: workspace.toggleDim()
        case .focusLeft: workspace.focusNeighbor(.left)
        case .focusRight: workspace.focusNeighbor(.right)
        case .focusUp: workspace.focusNeighbor(.up)
        case .focusDown: workspace.focusNeighbor(.down)
        case .swapLeft: workspace.swapNeighbor(.left)
        case .swapRight: workspace.swapNeighbor(.right)
        case .swapUp: workspace.swapNeighbor(.up)
        case .swapDown: workspace.swapNeighbor(.down)
        default: break
        }
    }
}
