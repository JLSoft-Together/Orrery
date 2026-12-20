import Foundation
import OrreryBridge
import OrreryUI
import FeatureWorkspace
import FeatureAgentTools

extension AppModel {
    public func debugDemoRound7(_ scene: String, root: String?) async {
        overlay = nil
        let first = monitor.state.orderedTerminals.first
        if let first, workspace.layout.isEmpty { openSession(first.id) }
        switch scene {
        case "run":
            run.cwd = root ?? first?.cwd
            page = .run
            await run.refresh()
        case "devices":
            page = .devices
            await devices.reload()
        case "disk":
            page = .disk
            await disk.reload()
        case "history":
            page = .history
            refreshHistory()
        case "plan":
            page = .workspace
            if let root { planBoard = PlanBoardModel(root: root) }
            overlay = .planBoard
            await planBoard?.reload()
        case "prompts":
            page = .workspace
            await prompts.load()
            overlay = .prompts
        case "queue":
            page = .workspace
            guard let id = workspace.focusedTab?.id else { return }
            if queues.queue(id).items.isEmpty {
                _ = queues.add(id, text: "Run the unit tests and fix failures")
                _ = queues.add(id, text: "Update CHANGELOG for {branch}")
            }
            overlay = .queue(id)
        case "toast":
            page = .workspace
            let id = workspace.layout.openShell(title: L.s("ws.shellTitle"), cwd: root)
            closeTab(id)
        case "secret":
            secretHits = SecretScan.scan([(path: "config/deploy.env", text: "AWS_SECRET_ACCESS_KEY=wJalrXUtnFEMIK7MDENGbPxRfiCYEXAMPLEKEY12\nGITHUB_TOKEN=ghp_abcdefghijklmnopqrstuvwxyz0123456789\n")])
            overlay = .secretGuard
        case "settingsRemote":
            openSettings("remote")
            await settings.refreshPage()
        case "settingsSearch":
            openSettings()
            settings.query = "tele"
        case "projectsR7":
            overlay = .projects
        case "paletteScopes":
            await prompts.load()
            overlay = .commands
        case "layoutsR7":
            layouts.save(workspace.layout.snapshot(name: "Review"))
            layouts.setStart("Review")
            overlay = .layouts
        default:
            break
        }
        try? await Task.sleep(for: .seconds(0.6))
    }
}
