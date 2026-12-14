import AppKit
import SwiftTerm
import COrrery
import S2Core
import os

final class LatencyProbe: @unchecked Sendable {
    let lock = NSLock()
    var keyToFeed = Samples()
    var feedToRender = Samples()
    var total = Samples()
    var timeouts = 0
    let pane: PaneCtl
    init(_ p: PaneCtl) { pane = p }

    func fireKey(_ ch: String, window: NSWindow) {
        let t0 = nowNs()
        let sid = signposter.makeSignpostID()
        let st = signposter.beginInterval("keyToFrame", id: sid)
        pane.echoFedNs = 0
        let ev = NSEvent.keyEvent(with: .keyDown, location: .zero, modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber, context: nil, characters: ch, charactersIgnoringModifiers: ch, isARepeat: false, keyCode: 0)!
        pane.view.keyDown(with: ev)
        let p = pane
        DispatchQueue.global(qos: .userInteractive).async { [self] in
            var fedNs: UInt64 = 0
            var renderedNs: UInt64 = 0
            let deadline = nowNs() + 300_000_000
            while nowNs() < deadline {
                let f = p.echoFedNs
                if f != 0 {
                    if fedNs == 0 { fedNs = f }
                    if p.view.diagnostics.renders > p.echoRenders { renderedNs = nowNs(); break }
                }
                usleep(30)
            }
            signposter.endInterval("keyToFrame", st)
            lock.lock()
            if renderedNs == 0 || fedNs == 0 { timeouts += 1 } else {
                keyToFeed.add(Double(fedNs &- t0) / 1e6)
                feedToRender.add(Double(renderedNs &- fedNs) / 1e6)
                total.add(Double(renderedNs - t0) / 1e6)
            }
            lock.unlock()
        }
    }

    func report(_ label: String) {
        lock.lock(); defer { lock.unlock() }
        print("\(label) key->feed:    " + keyToFeed.line("ms"))
        print("\(label) feed->render: " + feedToRender.line("ms"))
        print("\(label) key->render:  " + total.line("ms") + " timeouts=\(timeouts)")
    }
}

@MainActor
final class Runner {
    let h: Harness
    let o: Opts
    var probe: LatencyProbe?
    var cpu0 = 0.0
    var main0 = 0.0
    var t0 = 0.0
    var fp0 = 0.0
    var keyTimer: Timer?
    var tickTimer: Timer?
    var keyN = 0

    init(_ h: Harness) { self.h = h; o = h.opts }

    func begin() {
        t0 = CACurrentMediaTime()
        cpu0 = cpuSeconds()
        main0 = mainThreadCpuSeconds(h.mainPort)
        fp0 = physFootprintMiB()
        h.sampler.deltas = Samples()
        h.sampler.count = 0
        h.sampler.last = 0
        for p in h.panes { p.view.resetDiagnostics() }
    }

    func startStreams(from: Int, total: UInt64 = 0, chunk: Int = 65536, rate: UInt64) {
        for i in from..<h.panes.count { orrery_spike_start_stream(UInt64(i + 1), total, chunk, rate) }
    }

    func startTyping(every ms: Double) {
        let pr = LatencyProbe(h.panes[0])
        probe = pr
        let chars = Array("abcdefghijklmnopqrstuvwxyz0123456789")
        keyTimer = Timer.scheduledTimer(withTimeInterval: ms / 1000, repeats: true) { [self] _ in
            pr.fireKey(String(chars[keyN % chars.count]), window: h.window)
            keyN += 1
        }
        RunLoop.main.add(keyTimer!, forMode: .common)
    }

    func finish(extra: () -> Void = {}) {
        let dt = CACurrentMediaTime() - t0
        keyTimer?.invalidate()
        for i in 0..<h.panes.count { orrery_spike_stop_stream(UInt64(i + 1)) }
        let cpu = cpuSeconds() - cpu0
        let mainCpu = mainThreadCpuSeconds(h.mainPort) - main0
        print(String(format: "[%@ renderer=%@ feed=%@ panes=%d rate=%llu] wall=%.1fs process_cpu=%.1f%% main_thread_cpu=%.1f%% footprint=%.1f MiB (delta %.1f)", o.scenario, o.renderer, o.feed.rawValue, o.panes, o.rate, dt, cpu / dt * 100, mainCpu / dt * 100, physFootprintMiB(), physFootprintMiB() - fp0))
        h.sampler.report("frames", seconds: dt)
        for (i, p) in h.panes.enumerated() {
            let d = p.view.diagnostics
            print("pane\(i + 1) fedBytes=\(p.fedBytes) frames=\(d.frames) renders=\(d.renders) ticks=\(d.ticks) idleTicks=\(d.idleTicks) pauses=\(d.pauses)")
        }
        probe?.report("typing")
        print("hub queued panes: \((1...max(1, h.panes.count)).map { PaneCtl.hub.queued(UInt64($0)) })")
        extra()
        fflush(stdout)
        exit(0)
    }

    func run() {
        switch o.scenario {
        case "typing": typing()
        case "flood": flood()
        case "scroll": scroll()
        case "sixpane": sixpane()
        case "resize": resize()
        case "hidden": hidden()
        case "ram": ram()
        default: print("unknown scenario"); exit(2)
        }
    }

    func after(_ s: Double, _ f: @escaping () -> Void) {
        DispatchQueue.main.asyncAfter(deadline: .now() + s, execute: f)
    }

    func typing() {
        after(1.0) { [self] in
            if o.panes > 1 { startStreams(from: 1, rate: o.rate) }
            after(1.0) { [self] in
                begin()
                startTyping(every: 47)
                after(o.seconds) { [self] in finish() }
            }
        }
    }

    func flood() {
        after(1.0) { [self] in
            begin()
            startTyping(every: 100)
            let total: UInt64 = 100 * 1048576
            orrery_spike_start_stream(1, total, 65536, 0)
            let started = nowNs()
            var doneAt: UInt64 = 0
            tickTimer = Timer.scheduledTimer(withTimeInterval: 0.05, repeats: true) { [self] _ in
                if doneAt == 0, !orrery_spike_stream_running(1) { doneAt = nowNs(); print(String(format: "rust stream done (cb returned) after %.2f s; hub queued=%d", Double(doneAt - started) / 1e9, PaneCtl.hub.queued(1))) }
                if doneAt != 0, PaneCtl.hub.queued(1) == 0 || o.feed == .direct {
                    let el = Double(nowNs() - started) / 1e9
                    print(String(format: "100 MiB fully fed after %.2f s => %.1f MiB/s", el, 100 / el))
                    tickTimer?.invalidate()
                    after(0.5) { [self] in finish() }
                }
            }
            RunLoop.main.add(tickTimer!, forMode: .common)
        }
    }

    func scroll() {
        after(0.5) { [self] in
            orrery_spike_start_stream(1, 3500 * 90, 65536, 0)
            after(2.0) { [self] in
                let v = h.panes[0].view
                begin()
                var dir = 1
                var n = 0
                tickTimer = Timer.scheduledTimer(withTimeInterval: 1.0 / 240, repeats: true) { _ in
                    if n % 600 == 0 { dir = -dir }
                    if dir > 0 { v.scrollUp(lines: 3) } else { v.scrollDown(lines: 3) }
                    n += 1
                }
                RunLoop.main.add(tickTimer!, forMode: .common)
                after(o.seconds) { [self] in tickTimer?.invalidate(); finish { print("scroll steps=\(n) (3 lines each)") } }
            }
        }
    }

    func sixpane() {
        after(1.0) { [self] in
            startStreams(from: 0, rate: o.rate)
            after(1.0) { [self] in
                begin()
                after(o.seconds) { [self] in finish() }
            }
        }
    }

    func resize() {
        after(1.0) { [self] in
            startStreams(from: 0, rate: o.rate)
            after(1.0) { [self] in
                begin()
                var n = 0
                tickTimer = Timer.scheduledTimer(withTimeInterval: 1.0 / 30, repeats: true) { [self] _ in
                    n += 1
                    let w = 900 + 500 * abs(sin(Double(n) / 20))
                    let hh = 600 + 300 * abs(cos(Double(n) / 25))
                    h.window.setContentSize(NSSize(width: w, height: hh))
                    relayout()
                }
                RunLoop.main.add(tickTimer!, forMode: .common)
                after(o.seconds) { [self] in tickTimer?.invalidate(); finish { print("resize steps=\(n)") } }
            }
        }
    }

    func relayout() {
        guard let c = h.window.contentView else { return }
        let cols = h.panes.count <= 1 ? 1 : (h.panes.count <= 4 ? 2 : 3)
        let rows = (h.panes.count + cols - 1) / cols
        let w = c.bounds.width / Double(cols)
        let hh = c.bounds.height / Double(rows)
        for (i, p) in h.panes.enumerated() {
            p.view.frame = NSRect(x: Double(i % cols) * w, y: Double(i / cols) * hh, width: w - 2, height: hh - 2)
        }
    }

    func hidden() {
        after(1.0) { [self] in
            for p in h.panes.dropFirst() { p.view.isHidden = true }
            if o.rate > 0 { startStreams(from: 0, rate: o.rate) }
            after(1.0) { [self] in
                begin()
                after(o.seconds) { [self] in
                    finish { print("hidden panes=\(h.panes.dropFirst().filter { $0.view.isHidden }.count) visible=1, rate=\(o.rate) B/s each") }
                }
            }
        }
    }

    func ram() {
        after(1.0) { [self] in
            let base = physFootprintMiB()
            print(String(format: "baseline footprint with %d empty panes: %.1f MiB", h.panes.count, base))
            begin()
            for i in 0..<h.panes.count { orrery_spike_start_stream(UInt64(i + 1), 12 * 1048576, 65536, 0) }
            tickTimer = Timer.scheduledTimer(withTimeInterval: 0.2, repeats: true) { [self] _ in
                let running = (0..<h.panes.count).contains { orrery_spike_stream_running(UInt64($0 + 1)) }
                let q = (1...h.panes.count).reduce(0) { $0 + PaneCtl.hub.queued(UInt64($1)) }
                if !running && q == 0 {
                    tickTimer?.invalidate()
                    after(2.0) { [self] in
                        let full = physFootprintMiB()
                        print(String(format: "6 panes scrollback=%d full (12 MiB each): footprint %.1f MiB, delta %.1f MiB => %.1f MiB/pane (view+model+render)", o.scrollback, full, full - base, (full - base) / Double(h.panes.count)))
                        after(5.0) { [self] in
                            print(String(format: "after 5s idle: footprint %.1f MiB", physFootprintMiB()))
                            finish()
                        }
                    }
                }
            }
            RunLoop.main.add(tickTimer!, forMode: .common)
        }
    }
}
