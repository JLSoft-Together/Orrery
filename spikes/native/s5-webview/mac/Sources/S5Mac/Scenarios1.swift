import AppKit
import S5Core
import SwiftUI
import WebKit

extension Harness {
    func s51() async {
        let id = "S5.1"
        let (web, _) = await makeWeb()
        showShell(webs: [web])
        await sleep(600)
        let ticker = Ticker()
        var lagDev: [Double] = []
        var prev: (cw: CGFloat, ch: CGFloat, sp: CGFloat)?
        let c0 = Proc.cpuSnapshot()
        await ticker.run(view: window.contentView!, seconds: 10) { [self] n, t in
            if let p = prev {
                let r = webLayoutRect(web)
                let exp = CGRect(x: p.sp, y: 0, width: p.cw - p.sp, height: p.ch)
                lagDev.append(Double(maxRectDeviation(r, exp)))
            }
            let cw = 1100 + 200 * sin(2 * .pi * t / 4)
            let sp = 300 + 150 * sin(2 * .pi * t / 3)
            model.splitter = sp
            window.setContentSize(NSSize(width: cw, height: 700))
            let cs = window.contentView!.bounds.size
            prev = (cs.width, cs.height, sp)
        }
        let c1 = Proc.cpuSnapshot()
        await sleep(200)
        let st = model.splitter
        let cs = window.contentView!.bounds.size
        let settled = Double(maxRectDeviation(webLayoutRect(web), CGRect(x: st, y: 0, width: cs.width - st, height: cs.height)))
        let cpu = Proc.cpuPercent(from: c0, to: c1)
        let d = summarize(ticker.deltas)
        let w = summarize(ticker.workMs)
        let lag = summarize(lagDev)
        putText(id, "child_processes", Proc.children().map { Proc.name($0) }.joined(separator: "|"))
        put(id, "ticks", Double(ticker.deltas.count + 1), "n", digits: 0)
        put(id, "frame_interval_p50", d.p50, "ms")
        put(id, "frame_interval_p99", d.p99, "ms")
        put(id, "frame_interval_max", d.max, "ms")
        put(id, "frames_over_25ms", Double(ticker.deltas.filter { $0 > 25 }.count), "n", digits: 0)
        put(id, "handler_work_p99", w.p99, "ms")
        put(id, "rect_dev_vs_prev_tick_max", lag.max, "pt")
        put(id, "rect_dev_vs_prev_tick_p99", lag.p99, "pt")
        put(id, "rect_dev_settled", settled, "pt")
        put(id, "cpu_app_one_core", cpu.app, "%")
        put(id, "cpu_webcontent_one_core", cpu.web, "%")
        let ok = settled <= 0.5 && lag.max <= 1.0 && cpu.app < 30
        verdict(id, ok, "lech rect max \(fmt(lag.max, 2))pt, settled \(fmt(settled, 2))pt, CPU app \(fmt(cpu.app, 1))%; khung trang/den khong do bang anh, proxy = frame_interval_max")
        window.close()
    }

    func s52() async {
        let id = "S5.2"
        let (web, _) = await makeWeb()
        showShell(webs: [web])
        await sleep(600)
        var times: [Double] = []
        var missing = 0
        for i in 0..<100 {
            web.isHidden = true
            await sleep(30)
            let t0 = Proc.monotonic()
            web.isHidden = false
            _ = await js(web, "__frame(\(i)); return 0")
            await sleep(60)
            if let t1 = bridge.frames[i] { times.append((t1 - t0) * 1000) } else { missing += 1 }
        }
        web.isHidden = true
        await sleep(200)
        let visHidden = await js(web, "return document.visibilityState") as? String
        _ = await js(web, "__s.frames = 0; __raf(true); return 0")
        await sleep(300)
        let rafHidden = (await js(web, "return __s.frames") as? Int) ?? -1
        web.isHidden = false
        await sleep(300)
        let visShown = await js(web, "return document.visibilityState") as? String
        _ = await js(web, "__s.frames = 0; return 0")
        await sleep(300)
        let rafShown = (await js(web, "return __s.frames") as? Int) ?? -1
        _ = await js(web, "__raf(false); return 0")
        putText(id, "visibility_hidden_shown", "\(visHidden ?? "?")/\(visShown ?? "?")")
        put(id, "raf_frames_300ms_hidden", Double(rafHidden), "n", digits: 0)
        put(id, "raf_frames_300ms_shown", Double(rafShown), "n", digits: 0)
        var rafDelay: [Double] = []
        for _ in 0..<50 {
            web.isHidden = true
            await sleep(40)
            web.isHidden = false
            if let d = await js(web, "return await new Promise(r => { const t = performance.now(); requestAnimationFrame(() => r(performance.now() - t)); })") as? Double { rafDelay.append(d) }
            await sleep(40)
        }
        let rd = summarize(rafDelay)
        put(id, "page_side_rAF_after_show_p50", rd.p50, "ms")
        put(id, "page_side_rAF_after_show_max", rd.max, "ms")
        let s = summarize(times)
        put(id, "cycles", 100, "n", digits: 0)
        put(id, "show_to_first_frame_p50", s.p50, "ms")
        put(id, "show_to_first_frame_p95", s.p95, "ms")
        put(id, "show_to_first_frame_max", s.max, "ms")
        put(id, "no_frame_reply", Double(missing), "n", digits: 0)
        let st = await js(web, "return __state()") as? [String: Any]
        putText(id, "state_after", "\(st ?? [:])")
        verdict(id, s.p95 <= 16.7 && missing == 0, "p50 \(fmt(s.p50, 1))ms p95 \(fmt(s.p95, 1))ms (do = native show toi rAF dau + postMessage ve, gom 1 frame cho rAF)")
        window.close()
    }

    func s53() async {
        let id = "S5.3"
        let (web, _) = await makeWeb()
        showShell(webs: [web], size: NSSize(width: 1500, height: 900))
        await sleep(600)
        _ = await js(web, "document.getElementById('inp').value='keepme'; scrollTo(0, 700); return 0")
        await sleep(100)
        let snapView = NSImageView(frame: web.frame)
        snapView.imageScaling = .scaleAxesIndependently
        var showMs: [Double] = []
        var snapMs: [Double] = []
        var restoreOK = 0
        var sizes = ""
        for _ in 0..<20 {
            let t0 = Proc.monotonic()
            let cfg = WKSnapshotConfiguration()
            let img = try? await web.takeSnapshot(configuration: cfg)
            let t1 = Proc.monotonic()
            snapView.image = img
            snapView.frame = web.convert(web.bounds, to: window.contentView!)
            window.contentView!.addSubview(snapView)
            web.isHidden = true
            model.overlay = true
            let t2 = Proc.monotonic()
            snapMs.append((t1 - t0) * 1000)
            showMs.append((t2 - t0) * 1000)
            sizes = "\(Int(img?.size.width ?? 0))x\(Int(img?.size.height ?? 0)) pt"
            await sleep(120)
            model.overlay = false
            snapView.removeFromSuperview()
            web.isHidden = false
            await sleep(80)
            if let st = await js(web, "return __state()") as? [String: Any],
               (st["y"] as? Double ?? -1) == 700, (st["v"] as? String) == "keepme" { restoreOK += 1 }
        }
        let a = summarize(snapMs)
        let b = summarize(showMs)
        put(id, "viewport", Double(web.bounds.width * 2), "px_w")
        put(id, "viewport_h", Double(web.bounds.height * 2), "px_h")
        putText(id, "snapshot_size", sizes)
        put(id, "snapshot_p50", a.p50, "ms")
        put(id, "snapshot_max", a.max, "ms")
        put(id, "snapshot_to_overlay_p50", b.p50, "ms")
        put(id, "snapshot_to_overlay_max", b.max, "ms")
        put(id, "state_restored", Double(restoreOK), "of_20", digits: 0)
        window.close()

        let big = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1920, height: 1080), styleMask: [.borderless], backing: .buffered, defer: false)
        big.isReleasedWhenClosed = false
        let (bw, _) = await makeWeb()
        bw.frame = NSRect(x: 0, y: 0, width: 1920, height: 1080)
        big.contentView = bw
        big.orderFrontRegardless()
        await sleep(800)
        var bigMs: [Double] = []
        var bigSize = ""
        for _ in 0..<8 {
            let t0 = Proc.monotonic()
            let cfg = WKSnapshotConfiguration()
            cfg.snapshotWidth = 1920
            let img = try? await bw.takeSnapshot(configuration: cfg)
            bigMs.append((Proc.monotonic() - t0) * 1000)
            if let r = img?.representations.first { bigSize = "\(r.pixelsWide)x\(r.pixelsHigh) px" }
        }
        let g = summarize(bigMs)
        putText(id, "snapshot_1920x1080pt_size", bigSize)
        put(id, "snapshot_1920x1080pt_p50", g.p50, "ms")
        put(id, "snapshot_1920x1080pt_max", g.max, "ms")
        big.close()
        verdict(id, a.max <= 150 && g.p50 <= 150 && restoreOK == 20, "snapshot cua so \(Int(web.bounds.width))x\(Int(web.bounds.height))pt p50 \(fmt(a.p50, 1))ms; 1920x1080pt (=4K px) p50 \(fmt(g.p50, 1))ms; trang khoi phuc \(restoreOK)/20; 'thung' qua overlay chua kiem bang anh")
    }

    func s54() async {
        let id = "S5.4"
        let (web, _) = await makeWeb()
        showShell(webs: [web])
        await sleep(600)
        model.overlay = true
        await sleep(300)
        let hosting = window.contentView!
        let wr = webLayoutRect(web)
        let inWebOnly = CGPoint(x: wr.minX + 40, y: wr.maxY - 40)
        let center = CGPoint(x: wr.midX, y: wr.midY)
        let under = CGPoint(x: wr.minX + 20, y: wr.maxY - 20)
        func hit(_ p: CGPoint) -> NSView? { hosting.hitTest(hosting.convert(p, from: nil)) }
        let hitCenter = hit(center)
        _ = await js(web, "__s.clicks = 0; __s.wheel = 0; return 0")
        let hitCorner = hit(under)
        let overlayCenterBlocksWeb = !isInside(hitCenter, web)
        let overlayCornerBlocksWeb = !isInside(hitCorner, web)
        put(id, "hit_center_in_web", isInside(hitCenter, web) ? 1 : 0, "bool", digits: 0)
        put(id, "hit_corner_in_web", isInside(hitCorner, web) ? 1 : 0, "bool", digits: 0)
        _ = inWebOnly

        var evNo = 100
        func click(at p: CGPoint) {
            let types: [NSEvent.EventType] = [.mouseMoved, .leftMouseDown, .leftMouseUp]
            for t in types {
                evNo += 1
                let ev = NSEvent.mouseEvent(
                    with: t, location: p, modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime,
                    windowNumber: window.windowNumber, context: nil, eventNumber: evNo, clickCount: 1, pressure: t == .leftMouseUp ? 0 : 1
                )!
                NSApp.sendEvent(ev)
            }
        }
        putText(id, "app_active_key", "\(NSApp.isActive)/\(window.isKeyWindow)")
        _ = await js(web, "__s.clicks = 0; __s.wheel = 0; return 0")
        click(at: center)
        click(at: under)
        await sleep(300)
        let clicks = (await js(web, "return __s.clicks") as? Int) ?? -1
        put(id, "page_clicks_through_overlay", Double(clicks), "n", digits: 0)
        put(id, "overlay_taps", Double(model.overlayTaps), "n", digits: 0)

        let cg = CGEvent(scrollWheelEvent2Source: nil, units: .pixel, wheelCount: 1, wheel1: -300, wheel2: 0, wheel3: 0)!
        let sp = window.convertPoint(toScreen: center)
        let primary = NSScreen.screens[0].frame.height
        cg.location = CGPoint(x: sp.x, y: primary - sp.y)
        if let ev = NSEvent(cgEvent: cg) {
            for _ in 0..<5 { window.sendEvent(ev) }
        }
        await sleep(300)
        let y = (await js(web, "return scrollY") as? Double) ?? -1
        let wheel = (await js(web, "return __s.wheel") as? Int) ?? -1
        put(id, "page_scrollY_after_overlay_scroll", y, "px", digits: 0)
        put(id, "page_wheel_events", Double(wheel), "n", digits: 0)
        model.overlay = false
        await sleep(300)
        _ = await js(web, "__s.clicks = 0; __s.wheel = 0; return 0")
        window.makeFirstResponder(web)
        click(at: center)
        click(at: under)
        if let ev = NSEvent(cgEvent: cg) { for _ in 0..<5 { window.sendEvent(ev) } }
        await sleep(300)
        let ctlClicks = (await js(web, "return __s.clicks") as? Int) ?? -1
        let ctlWheel = (await js(web, "return __s.wheel") as? Int) ?? -1
        put(id, "control_no_overlay_clicks", Double(ctlClicks), "n", digits: 0)
        put(id, "control_no_overlay_wheel", Double(ctlWheel), "n", digits: 0)
        let ok = overlayCenterBlocksWeb && overlayCornerBlocksWeb && clicks == 0 && wheel == 0 && ctlClicks > 0
        verdict(id, ok, "hitTest tren overlay khong vao web (tam/goc), page nhan \(clicks) click va \(wheel) wheel; overlay_taps=\(model.overlayTaps)")
        window.close()
    }
}
