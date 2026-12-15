import AppKit
import AppShell

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    private let controller = AppController()

    func applicationDidFinishLaunching(_ notification: Notification) {
        controller.launch()
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { false }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        if !flag { controller.reopen() }
        return true
    }

    func applicationWillTerminate(_ notification: Notification) {
        controller.terminate()
    }

    func applicationSupportsSecureRestorableState(_ app: NSApplication) -> Bool { true }
}
