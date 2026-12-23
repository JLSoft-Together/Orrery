import AppKit
import AppShell

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    private let controller = AppController()

    func applicationWillFinishLaunching(_ notification: Notification) {
        controller.prepareLaunch()
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        controller.acquireInstance()
        controller.launch()
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { false }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        controller.reopenIfNoVisibleWindows(flag)
        return true
    }

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        controller.shouldTerminate()
    }

    func applicationWillTerminate(_ notification: Notification) {
        controller.terminate()
    }

    func applicationSupportsSecureRestorableState(_ app: NSApplication) -> Bool { true }
}
