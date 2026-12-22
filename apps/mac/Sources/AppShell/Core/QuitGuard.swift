import AppKit
import OrreryUI

enum QuitGuard {
    static func message(running: Int) -> String? {
        running > 0 ? L.f("quit.running", running) : nil
    }

    static func unanswered(running: Int, unsaved: Int) -> String {
        [L.s("quit.noAnswer"), unsaved > 0 ? L.f("quit.unsaved", unsaved) : nil, message(running: running)].compactMap { $0 }.joined(separator: "\n")
    }

    @MainActor
    static func confirm(running: Int) -> Bool {
        guard let text = message(running: running) else { return true }
        return ask(text, cancelFirst: false)
    }

    @MainActor
    static func confirmUnanswered(running: Int, unsaved: Int) -> Bool {
        ask(unanswered(running: running, unsaved: unsaved), cancelFirst: true)
    }

    @MainActor
    private static func ask(_ text: String, cancelFirst: Bool) -> Bool {
        let alert = NSAlert()
        alert.alertStyle = .warning
        alert.messageText = L.s("quit.title")
        alert.informativeText = text
        let titles = [L.s("quit.confirm"), L.s("action.cancel")]
        for title in cancelFirst ? titles.reversed() : titles { alert.addButton(withTitle: title) }
        let quit: NSApplication.ModalResponse = cancelFirst ? .alertSecondButtonReturn : .alertFirstButtonReturn
        return alert.runModal() == quit
    }
}
