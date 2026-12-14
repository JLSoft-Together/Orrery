import AppKit
import SwiftTerm
import COrrery
import S2Core

final class FrameSampler: NSObject {
    var deltas = Samples()
    var last: CFTimeInterval = 0
    var count = 0
    var link: CADisplayLink?
    func start(on view: NSView) {
        link = view.displayLink(target: self, selector: #selector(tick(_:)))
        link?.add(to: .main, forMode: .common)
    }
    @objc func tick(_ l: CADisplayLink) {
        let t = l.timestamp
        if last != 0 { deltas.add((t - last) * 1000) }
        last = t
        count += 1
    }
    func stop() { link?.invalidate() }
    func report(_ label: String, seconds: Double) {
        let over33 = deltas.values.filter { $0 > 33.4 }.count
        print(String(format: "%@ frames=%d fps=%.1f ", label, count, Double(count) / seconds) + deltas.line("ms") + " >33ms=\(over33)")
    }
}

func mainThreadCpuSeconds(_ port: mach_port_t) -> Double {
    var info = thread_basic_info()
    var count = mach_msg_type_number_t(MemoryLayout<thread_basic_info>.size / MemoryLayout<integer_t>.size)
    let kr = withUnsafeMutablePointer(to: &info) {
        $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
            thread_info(port, thread_flavor_t(THREAD_BASIC_INFO), $0, &count)
        }
    }
    guard kr == KERN_SUCCESS else { return 0 }
    let u = Double(info.user_time.seconds) + Double(info.user_time.microseconds) / 1e6
    let s = Double(info.system_time.seconds) + Double(info.system_time.microseconds) / 1e6
    return u + s
}

struct Opts {
    var scenario = "sixpane"
    var renderer = "cg"
    var feed = FeedMode.hub
    var seconds = 20.0
    var panes = 6
    var rate: UInt64 = 1_000_000
    var typed = true
    var scrollback = 3000
    var hideOthers = false
    var width = 1500.0
    var height = 900.0

    static func parse() -> Opts {
        var o = Opts()
        var it = CommandLine.arguments.dropFirst().makeIterator()
        if let s = it.next() { o.scenario = s }
        while let a = it.next() {
            switch a {
            case "--renderer": o.renderer = it.next() ?? "cg"
            case "--feed": o.feed = FeedMode(rawValue: it.next() ?? "hub") ?? .hub
            case "--seconds": o.seconds = Double(it.next() ?? "20") ?? 20
            case "--panes": o.panes = Int(it.next() ?? "6") ?? 6
            case "--rate": o.rate = UInt64(it.next() ?? "1000000") ?? 1_000_000
            case "--scrollback": o.scrollback = Int(it.next() ?? "3000") ?? 3000
            case "--no-type": o.typed = false
            case "--hide-others": o.hideOthers = true
            default: break
            }
        }
        return o
    }
}

@MainActor
final class Harness {
    let opts: Opts
    var window: NSWindow!
    var panes: [PaneCtl] = []
    let sampler = FrameSampler()
    let mainPort = mach_thread_self()

    init(_ o: Opts) { opts = o }

    func build() {
        window = NSWindow(contentRect: NSRect(x: 40, y: 60, width: opts.width, height: opts.height), styleMask: [.titled, .closable, .resizable, .miniaturizable], backing: .buffered, defer: false)
        window.title = "s2 \(opts.scenario) \(opts.renderer) \(opts.feed.rawValue)"
        let content = NSView(frame: window.contentLayoutRect)
        window.contentView = content
        let cols = opts.panes <= 1 ? 1 : (opts.panes <= 4 ? 2 : 3)
        let rows = (opts.panes + cols - 1) / cols
        let w = content.bounds.width / Double(cols)
        let h = content.bounds.height / Double(rows)
        for i in 0..<opts.panes {
            let f = NSRect(x: Double(i % cols) * w, y: Double(i / cols) * h, width: w - 2, height: h - 2)
            let p = PaneCtl(id: UInt64(i + 1), frame: f, mode: opts.feed, scrollback: opts.scrollback)
            content.addSubview(p.view)
            panes.append(p)
        }
        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
        if opts.renderer == "metal" {
            for p in panes {
                do { try p.view.setUseMetal(true) } catch { print("metal failed: \(error)") }
            }
        }
        window.makeFirstResponder(panes[0].view)
        gPanes = panes
        orrery_term_set_byte_cb(nil) { _, pane, ptr, len in
            guard let ptr else { return }
            let idx = Int(pane) - 1
            guard idx >= 0, idx < gPanes.count else { return }
            let p = gPanes[idx]
            p.ingest(ptr, len)
            if p.mode != .direct { p.wake() }
        }
        sampler.start(on: content)
    }
}

nonisolated(unsafe) var gPanes: [PaneCtl] = []
