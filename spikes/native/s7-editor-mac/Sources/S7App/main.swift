import AppKit
@testable import EditorKit
import Foundation

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    var window: NSWindow?
    var editor: EditorView?

    func applicationDidFinishLaunching(_ notification: Notification) {
        let frame = NSRect(x: 200, y: 200, width: 1000, height: 700)
        let window = NSWindow(
            contentRect: frame, styleMask: [.titled, .closable, .resizable, .miniaturizable], backing: .buffered,
            defer: false)
        window.title = "S7 Editor (TextKit 2)"
        let editor = EditorView(frame: NSRect(origin: .zero, size: frame.size))
        window.contentView = editor.scrollView
        let path = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : nil
        let text = path.flatMap { try? String(contentsOfFile: $0, encoding: .utf8) } ?? SampleCode.generate(lines: 2000)
        editor.load(text: text)
        editor.startBackgroundStatePass()
        editor.highlightVisible(sync: false)
        window.makeKeyAndOrderFront(nil)
        window.makeFirstResponder(editor.textView)
        self.window = window
        self.editor = editor
        NSApp.activate(ignoringOtherApps: true)
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
}

let app = NSApplication.shared
let delegate = AppDelegate()
app.delegate = delegate
app.setActivationPolicy(.regular)
app.run()
