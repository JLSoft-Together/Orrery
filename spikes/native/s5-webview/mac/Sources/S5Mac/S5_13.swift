import AppKit
import S5Core
import WebKit

extension Harness {
    func applyRegions(_ web: MaskedWebView, _ rects: [CGRect]) -> Double {
        let t0 = Proc.monotonic()
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        web.regions = rects
        let mask = (web.layer?.mask as? CAShapeLayer) ?? CAShapeLayer()
        mask.frame = web.bounds
        mask.path = maskPath(rects)
        if web.layer?.mask == nil { web.layer?.mask = mask }
        CATransaction.commit()
        return (Proc.monotonic() - t0) * 1000
    }

    func pixel(_ rep: NSBitmapImageRep, _ x: Double, _ y: Double, scale: Double) -> (r: Double, g: Double, b: Double)? {
        guard let c = rep.colorAt(x: Int(x * scale), y: Int(y * scale))?.usingColorSpace(.sRGB) else { return nil }
        return (Double(c.redComponent), Double(c.greenComponent), Double(c.blueComponent))
    }

    func captureWindow(_ w: NSWindow) -> NSBitmapImageRep? {
        typealias Fn = @convention(c) (CGRect, UInt32, UInt32, UInt32) -> Unmanaged<CGImage>?
        guard let sym = dlsym(UnsafeMutableRawPointer(bitPattern: -2), "CGWindowListCreateImage") else { return nil }
        let fn = unsafeBitCast(sym, to: Fn.self)
        guard let img = fn(.null, 1 << 3, UInt32(w.windowNumber), 1 << 0)?.takeRetainedValue() else { return nil }
        let rep = NSBitmapImageRep(cgImage: img)
        if let dump = ProcessInfo.processInfo.environment["S5_DUMP"], let png = rep.representation(using: .png, properties: [:]) {
            try? png.write(to: URL(fileURLWithPath: dump))
        }
        return rep
    }

    func s513() async {
        let id = "S5.13"
        let size = NSSize(width: 1200, height: 760)
        let w = NSWindow(contentRect: NSRect(origin: NSPoint(x: 60, y: 60), size: size), styleMask: [.borderless], backing: .buffered, defer: false)
        w.isReleasedWhenClosed = false
        window = w
        let container = NSView(frame: NSRect(origin: .zero, size: size))
        container.wantsLayer = true
        container.layer?.backgroundColor = NSColor(red: 1, green: 0, blue: 0, alpha: 1).cgColor
        container.autoresizesSubviews = false
        w.contentView = container
        let (wv, _) = await makeWeb(html: Page.html(color: "#2a6df4"), masked: true)
        guard let web = wv as? MaskedWebView else { return }
        web.frame = container.bounds
        web.wantsLayer = true
        container.addSubview(web)
        w.orderFrontRegardless()

        let dialog = CGRect(x: 450, y: 250, width: 300, height: 200)
        func layout(_ sp: CGFloat) -> (web: [CGRect], native: [CGRect]) {
            splitPanes(width: container.bounds.width, height: container.bounds.height, gap: 8, splitter: sp)
        }
        var l = layout(400)
        _ = applyRegions(web, l.web + [dialog])
        await sleep(700)

        func hit(_ p: CGPoint) -> NSView? {
            container.hitTest(CGPoint(x: p.x, y: container.bounds.height - p.y))
        }
        func inWeb(_ p: CGPoint) -> Bool { isInside(hit(p), web) }
        var gapHits = 0
        var gapTotal = 0
        for n in l.native {
            for (fx, fy) in [(0.5, 0.2), (0.5, 0.5), (0.5, 0.8)] {
                let p = CGPoint(x: n.minX + n.width * fx, y: n.minY + n.height * fy)
                if dialog.contains(p) { continue }
                gapTotal += 1
                if !inWeb(p) { gapHits += 1 }
            }
        }
        var paneHits = 0
        for r in l.web + [dialog] where inWeb(CGPoint(x: r.midX, y: r.midY)) { paneHits += 1 }
        put(id, "native_gap_points_reaching_native", Double(gapHits), "of_\(gapTotal)", digits: 0)
        put(id, "web_region_centers_reaching_web", Double(paneHits), "of_4", digits: 0)

        var pixOK = "chua kiem"
        if let rep = captureWindow(w) {
            let scale = Double(rep.pixelsWide) / Double(size.width)
            func isRed(_ p: (r: Double, g: Double, b: Double)?) -> Bool { p.map { $0.r > 0.8 && $0.g < 0.2 && $0.b < 0.2 } ?? false }
            func isBlue(_ p: (r: Double, g: Double, b: Double)?) -> Bool { p.map { $0.b > 0.6 && $0.r < 0.5 } ?? false }
            let g = l.native[0]
            let gapPix = pixel(rep, Double(g.midX), 300, scale: scale)
            let paneL = l.web[0]
            let panePix = pixel(rep, Double(paneL.midX), Double(paneL.minY) + 300, scale: scale)
            let g2 = l.native[1]
            let gap2 = pixel(rep, Double(g2.midX) + 100, Double(g2.midY), scale: scale)
            func hex(_ p: (r: Double, g: Double, b: Double)?) -> String { p.map { String(format: "%.2f/%.2f/%.2f", $0.r, $0.g, $0.b) } ?? "nil" }
            putText(id, "pixel_rgb", "gap1=\(hex(gapPix)) gap2=\(hex(gap2)) pane=\(hex(panePix)) at gap1x=\(g.midX) pane0x=\(paneL.midX) g2=(\(g2.midX + 100),\(g2.midY))")
            var grid = ""
            for gy in stride(from: 40.0, to: 760, by: 120) {
                for gx in stride(from: 40.0, to: 1200, by: 120) {
                    let q = pixel(rep, gx, gy, scale: scale)
                    grid += (q.map { $0.r > 0.8 && $0.g < 0.2 ? "R" : ($0.b > 0.6 && $0.r < 0.5 ? "B" : ($0.r > 0.9 && $0.g > 0.9 ? "W" : "?")) } ?? "-")
                }
                grid += "/"
            }
            putText(id, "pixel_grid_topleft_rows", grid)
            let blank = !grid.contains("R") && !grid.contains("B")
            pixOK = blank ? "pixel CHUA DO: capture cua so tra anh trong (thieu quyen Screen Recording cho process chay), chay lai --only 13 voi quyen" : "gap1red=\(isRed(gapPix)) gap2red=\(isRed(gap2)) paneblue=\(isBlue(panePix)) scale=\(fmt(scale, 1)) dim=\(rep.pixelsWide)x\(rep.pixelsHigh)"
        } else {
            pixOK = "chup cua so khong duoc (CGWindowListCreateImage khong tra anh, thieu quyen Screen Recording)"
        }
        putText(id, "pixel_check", pixOK)

        let ticker = Ticker()
        var apply: [Double] = []
        let c0 = Proc.cpuSnapshot()
        await ticker.run(view: container, seconds: 10) { [self] _, t in
            let sp = 400 + 250 * sin(2 * .pi * t / 3)
            l = layout(sp)
            let extra = Int(t * 2) % 2 == 0 ? [dialog] : []
            apply.append(applyRegions(web, l.web + extra))
        }
        let cpu = Proc.cpuPercent(from: c0, to: Proc.cpuSnapshot())
        let d = summarize(ticker.deltas)
        let a = summarize(apply)
        put(id, "drag_frame_interval_p50", d.p50, "ms")
        put(id, "drag_frame_interval_p99", d.p99, "ms")
        put(id, "drag_frame_interval_max", d.max, "ms")
        put(id, "drag_frames_over_25ms", Double(ticker.deltas.filter { $0 > 25 }.count), "n", digits: 0)
        put(id, "region_apply_p50", a.p50, "ms", digits: 4)
        put(id, "region_apply_p99", a.p99, "ms", digits: 4)
        put(id, "region_apply_max", a.max, "ms", digits: 4)
        put(id, "drag_cpu_app_one_core", cpu.app, "%")
        put(id, "drag_cpu_web_one_core", cpu.web, "%")

        var tabApply: [Double] = []
        var consistent = 0
        for i in 0..<100 {
            let n = [3, 2, 4, 1][i % 4]
            let rs = Array((l.web + [dialog]).prefix(n))
            tabApply.append(applyRegions(web, rs))
            let bb = (web.layer?.mask as? CAShapeLayer)?.path?.boundingBoxOfPath ?? .null
            let u = rs.reduce(CGRect.null) { $0.union($1) }
            if bb == u || (rs.isEmpty && bb.isNull) { consistent += 1 }
            await sleep(10)
        }
        let t = summarize(tabApply)
        put(id, "tab_switch_apply_p50", t.p50, "ms", digits: 4)
        put(id, "tab_switch_apply_max", t.max, "ms", digits: 4)
        put(id, "tab_switch_mask_consistent", Double(consistent), "of_100", digits: 0)

        let pixelBad = pixOK.contains("gap1red=false") || pixOK.contains("paneblue=false")
        let ok = gapHits == gapTotal && paneHits == 4 && a.max <= 16.7 && t.max <= 16.7 && !pixelBad
        verdict(id, ok, "mask CAShapeLayer + hitTest nil ngoai vung: gap toi native \(gapHits)/\(gapTotal), vung web \(paneHits)/4, doi vung p99 \(fmt(a.p99, 3))ms max \(fmt(a.max, 3))ms (<=16.7), keo splitter frame max \(fmt(d.max, 1))ms; \(pixOK)")
        w.close()
    }
}
