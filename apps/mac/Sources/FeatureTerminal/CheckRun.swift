import Foundation
import SwiftTerm

@MainActor
final class CheckRun: NSObject, @preconcurrency LocalProcessTerminalViewDelegate {
    private var done: (@MainActor (Int32?) -> Void)?

    init(_ done: @escaping @MainActor (Int32?) -> Void) {
        self.done = done
    }

    func finish(_ code: Int32?) {
        let next = done
        done = nil
        next?(code)
    }

    func processTerminated(source: TerminalView, exitCode: Int32?) {
        finish(exitCode)
    }

    func sizeChanged(source: LocalProcessTerminalView, newCols: Int, newRows: Int) {}

    func setTerminalTitle(source: LocalProcessTerminalView, title: String) {}

    func hostCurrentDirectoryUpdate(source: TerminalView, directory: String?) {}
}

extension TerminalRegistry {
    public func runCheck(_ tabId: String, script: String, done: @escaping @MainActor (Int32?) -> Void) {
        guard views[tabId] == nil else { return done(nil) }
        checks[tabId] = CheckRun(done)
        runOnStart(tabId, script: script)
    }

    nonisolated static func checkArgs(script: String) -> [String] {
        ["-i", "-c", script]
    }
}
