import AppKit
import OrreryUI

enum QuitGuard {
    static func message(running: Int) -> String? {
        running > 0 ? L.f("quit.running", running) : nil
    }

    @MainActor
    static func confirm(running: Int) -> Bool {
        guard let text = message(running: running) else { return true }
        let alert = NSAlert()
        alert.alertStyle = .warning
        alert.messageText = L.s("quit.title")
        alert.informativeText = text
        alert.addButton(withTitle: L.s("quit.confirm"))
        alert.addButton(withTitle: L.s("action.cancel"))
        return alert.runModal() == .alertFirstButtonReturn
    }
}
