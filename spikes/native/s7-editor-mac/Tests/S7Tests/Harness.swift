import AppKit
import XCTest
@testable import EditorKit

@MainActor
enum Harness {
    static func makeEditor(text: String, size: NSSize = NSSize(width: 1000, height: 700)) -> (EditorView, NSWindow) {
        _ = NSApplication.shared
        let window = NSWindow(
            contentRect: NSRect(origin: NSPoint(x: -5000, y: -5000), size: size),
            styleMask: [.titled, .resizable], backing: .buffered, defer: false)
        let editor = EditorView(frame: NSRect(origin: .zero, size: size))
        window.isReleasedWhenClosed = false
        window.contentView = editor.scrollView
        window.orderBack(nil)
        editor.load(text: text)
        window.makeFirstResponder(editor.textView)
        return (editor, window)
    }

    static func settle(_ editor: EditorView, _ window: NSWindow) {
        editor.scrollView.layoutSubtreeIfNeeded()
        editor.textView.layoutSubtreeIfNeeded()
        window.displayIfNeeded()
        editor.scrollView.verticalRulerView?.displayIfNeeded()
    }

    static func pump(_ seconds: TimeInterval = 0.05) {
        RunLoop.current.run(until: Date().addingTimeInterval(seconds))
    }

    static func waitUntil(timeout: TimeInterval = 5, _ cond: () -> Bool) -> Bool {
        let end = Date().addingTimeInterval(timeout)
        while Date() < end {
            if cond() { return true }
            pump(0.005)
        }
        return cond()
    }

    static func footprintMB() -> Double {
        var info = task_vm_info_data_t()
        var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<integer_t>.size)
        let r = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
                task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count)
            }
        }
        return r == KERN_SUCCESS ? Double(info.phys_footprint) / 1_048_576 : -1
    }

    static func percentile(_ values: [Double], _ p: Double) -> Double {
        guard !values.isEmpty else { return 0 }
        let s = values.sorted()
        return s[min(s.count - 1, Int(Double(s.count - 1) * p))]
    }
}
