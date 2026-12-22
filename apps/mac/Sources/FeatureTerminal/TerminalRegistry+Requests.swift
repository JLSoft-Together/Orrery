import Foundation
import OrreryBridge
import OrreryUI

extension TerminalRegistry {
    public func spawnNow(_ tabId: String, open: HubOpen, cwd: String?, command: String?, palette: Palette) {
        guard views[tabId] == nil else { return }
        reopen[tabId] = open
        _ = view(for: tabId, cwd: cwd, command: command, palette: palette)
    }

    public func wakeNow(_ tabId: String, cwd: String?, command: String?, processId: Int?, palette: Palette) {
        if deferredIds.contains(tabId) {
            _ = view(for: tabId, cwd: cwd, command: command, processId: processId, palette: palette)
        } else if isParked(tabId) {
            wake(tabId)
        }
    }
}
