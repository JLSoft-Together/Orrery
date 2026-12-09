import AppKit
import ImeKit
import SwiftTerm
import SwiftUI

struct FieldDemo: View {
    @State private var text = ""
    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text("SwiftUI TextField").font(.caption)
            TextField("go tieng Viet vao day", text: $text).textFieldStyle(.roundedBorder)
            Text("value: \(text)").font(.caption).foregroundStyle(.secondary)
        }
        .padding(8)
    }
}

final class Echo: NSObject, TerminalViewDelegate {
    weak var term: TerminalView?
    var onBytes: (([UInt8]) -> Void)?
    func sizeChanged(source: TerminalView, newCols: Int, newRows: Int) {}
    func setTerminalTitle(source: TerminalView, title: String) {}
    func hostCurrentDirectoryUpdate(source: TerminalView, directory: String?) {}
    func send(source: TerminalView, data: ArraySlice<UInt8>) {
        onBytes?(Array(data))
        var out: [UInt8] = []
        for b in data {
            if b == 13 { out += [13, 10] } else if b == 0x7f { out += [8, 32, 8] } else { out.append(b) }
        }
        source.feed(byteArray: out[...])
    }
    func scrolled(source: TerminalView, position: Double) {}
    func requestOpenLink(source: TerminalView, request: TerminalLinkRequest) {}
    func clipboardCopy(source: TerminalView, content: Data) {}
    func rangeChanged(source: TerminalView, startY: Int, endY: Int) {}
}

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    var window: NSWindow!
    let echo = Echo()
    let stockEcho = Echo()
    let label = NSTextField(labelWithString: "PTY bytes: (none)")
    var log: [UInt8] = []

    func applicationDidFinishLaunching(_ n: Notification) {
        let root = NSView(frame: NSRect(x: 0, y: 0, width: 1100, height: 720))
        let patched = ImeTerminalView(frame: NSRect(x: 10, y: 400, width: 540, height: 280))
        patched.attach(echo)
        let stock = TerminalView(frame: NSRect(x: 560, y: 400, width: 530, height: 280))
        stock.terminalDelegate = stockEcho
        for t in [patched, stock] as [TerminalView] {
            t.font = NSFont.monospacedSystemFont(ofSize: 14, weight: .regular)
            root.addSubview(t)
        }
        echo.onBytes = { [weak self] b in self?.record(b, "patched") }
        stockEcho.onBytes = { [weak self] b in self?.record(b, "stock") }
        let tv = NSTextView(usingTextLayoutManager: true)
        tv.isRichText = false
        tv.font = NSFont.monospacedSystemFont(ofSize: 14, weight: .regular)
        let scroll = NSScrollView(frame: NSRect(x: 10, y: 120, width: 540, height: 230))
        scroll.documentView = tv
        scroll.hasVerticalScroller = true
        tv.autoresizingMask = [.width]
        root.addSubview(scroll)
        let host = NSHostingView(rootView: FieldDemo())
        host.frame = NSRect(x: 560, y: 250, width: 530, height: 100)
        root.addSubview(host)
        label.frame = NSRect(x: 10, y: 80, width: 1080, height: 22)
        label.font = NSFont.monospacedSystemFont(ofSize: 12, weight: .regular)
        root.addSubview(label)
        let caption = NSTextField(labelWithString: "Trai tren: terminal SwiftTerm co patch (ImeTerminalView) | Phai tren: SwiftTerm nguyen ban | Trai duoi: NSTextView TextKit 2 | Phai: SwiftUI TextField. Doi bo go bang Ctrl+Space.")
        caption.frame = NSRect(x: 10, y: 20, width: 1080, height: 44)
        caption.maximumNumberOfLines = 2
        root.addSubview(caption)
        window = NSWindow(contentRect: root.frame, styleMask: [.titled, .closable, .resizable], backing: .buffered, defer: false)
        window.title = "Orrery S3 IME mac"
        window.contentView = root
        window.makeKeyAndOrderFront(nil)
        window.makeFirstResponder(patched)
        patched.installFocusGuard()
        NSApp.activate(ignoringOtherApps: true)
    }

    func record(_ b: [UInt8], _ who: String) {
        log += b
        if log.count > 200 { log.removeFirst(log.count - 200) }
        label.stringValue = "PTY bytes (\(who)): " + String(decoding: log, as: UTF8.self).replacingOccurrences(of: "\r", with: "<CR>").replacingOccurrences(of: "\u{7f}", with: "<BS>")
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ s: NSApplication) -> Bool { true }
}

let args = CommandLine.arguments
if let i = args.firstIndex(of: "--gen-fixtures"), i + 1 < args.count {
    let dir = URL(fileURLWithPath: args[i + 1])
    try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    for f in FixtureSet.all() { try ImeReplay.write(f, to: dir) }
    print("wrote \(FixtureSet.all().count) fixtures")
    exit(0)
}
let app = NSApplication.shared
app.setActivationPolicy(.regular)
nonisolated(unsafe) let delegate = MainActor.assumeIsolated { AppDelegate() }
app.delegate = delegate
app.run()
