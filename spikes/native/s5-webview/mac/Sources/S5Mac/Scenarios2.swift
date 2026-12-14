import AppKit
import S5Core
import SwiftUI
import WebKit

extension Harness {
    func s56() async {
        let id = "S5.6"
        let (web, _) = await makeWeb()
        showShell(webs: [web])
        await sleep(700)
        guard let field = findSubview(window.contentView!, NSTextField.self) else {
            verdict(id, nil, "khong tim thay NSTextField trong SwiftUI TextField")
            window.close()
            return
        }
        var wrong = 0
        var lostWeb = 0
        var lostNative = 0
        var nativeTyped = 0
        var webTyped = 0
        for i in 0..<50 {
            let toWeb = i % 2 == 1
            if toWeb {
                window.makeFirstResponder(web)
                _ = await js(web, "document.getElementById('inp').focus(); return 0")
                await sleep(40)
                let inWeb = isInside(window.firstResponder as? NSView, web)
                let st = await js(web, "return __state()") as? [String: Any]
                let hasFocus = st?["focus"] as? Bool ?? false
                let fieldEditing = field.currentEditor() != nil
                if !(inWeb && hasFocus && !fieldEditing) { wrong += 1 }
                let before = (st?["v"] as? String)?.count ?? 0
                sendKeyPair("b", code: 11)
                await sleep(60)
                let after = ((await js(web, "return __state()") as? [String: Any])?["v"] as? String)?.count ?? 0
                webTyped += 1
                if after != before + 1 { lostWeb += 1 }
            } else {
                window.makeFirstResponder(field)
                field.currentEditor()?.selectedRange = NSRange(location: (field.currentEditor()?.string as NSString?)?.length ?? 0, length: 0)
                await sleep(40)
                let editing = field.currentEditor() != nil
                let st = await js(web, "return __state()") as? [String: Any]
                let hasFocus = st?["focus"] as? Bool ?? true
                if !(editing && !hasFocus) { wrong += 1 }
                let before = model.text.count
                sendKeyPair("a", code: 0)
                await sleep(40)
                nativeTyped += 1
                if model.text.count != before + 1 { lostNative += 1 }
            }
        }
        put(id, "switches", 50, "n", digits: 0)
        put(id, "focus_state_wrong", Double(wrong), "n", digits: 0)
        put(id, "web_chars_typed", Double(webTyped), "n", digits: 0)
        put(id, "web_chars_lost", Double(lostWeb), "n", digits: 0)
        put(id, "native_chars_typed", Double(nativeTyped), "n", digits: 0)
        put(id, "native_chars_lost", Double(lostNative), "n", digits: 0)

        window.makeFirstResponder(field)
        window.selectNextKeyView(nil)
        await sleep(100)
        let afterTab = window.firstResponder
        putText(id, "tab_from_native_field_goes_to", afterTab.map { String(describing: type(of: $0)) } ?? "nil")
        putText(id, "tab_enters_web", isInside(afterTab as? NSView, web) ? "yes" : "no")
        window.makeFirstResponder(web)
        window.selectNextKeyView(nil)
        await sleep(100)
        putText(id, "tab_from_web_goes_to", window.firstResponder.map { String(describing: type(of: $0)) } ?? "nil")
        verdict(id, wrong == 0 && lostWeb == 0 && lostNative == 0, "50 lan chuyen focus: sai \(wrong), mat ky tu web \(lostWeb)/\(webTyped), native \(lostNative)/\(nativeTyped) (ky tu tong hop bang NSEvent, IME Telex that = QA tay CHUA DO)")
        window.close()
    }

    func s57() async {
        let id = "S5.7"
        let (app, _) = await makeWeb(html: Page.html(title: "app"))
        let (guest, _) = await makeWeb(html: Page.html(title: "guest", color: "#1a9d5b"))
        showShell(webs: [app, guest])
        await sleep(800)
        var fired: [String: Int] = [:]
        let mon = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { ev in
            let f = ev.modifierFlags.intersection(.deviceIndependentFlagsMask)
            if f == .command, ev.charactersIgnoringModifiers == "k" { fired["cmdK", default: 0] += 1; return nil }
            if f == .control, ev.keyCode == 48 { fired["ctrlTab", default: 0] += 1; return nil }
            if f == .command, ev.charactersIgnoringModifiers == "=" { fired["zoom", default: 0] += 1; return nil }
            return ev
        }
        var allOK = true
        for (name, web) in [("app", app), ("guest", guest)] {
            window.makeFirstResponder(web)
            _ = await js(web, "document.getElementById('inp').focus(); __s.keys = 0; return 0")
            await sleep(60)
            sendKeyPair("k", code: 40, flags: .command)
            sendKeyPair("\t", code: 48, flags: .control)
            sendKeyPair("=", code: 24, flags: .command)
            await sleep(150)
            let keys = (await js(web, "return __s.keys") as? Int) ?? -1
            put(id, "\(name)_page_keydown_received", Double(keys), "n", digits: 0)
            if keys != 0 { allOK = false }
            sendKeyPair("x", code: 7)
            await sleep(80)
            let ctrl = (await js(web, "return __s.keys") as? Int) ?? -1
            put(id, "\(name)_control_key_reaches_page", Double(ctrl), "n", digits: 0)
            if ctrl != 1 { allOK = false }
        }
        if let m = mon { NSEvent.removeMonitor(m) }
        put(id, "monitor_cmdK", Double(fired["cmdK"] ?? 0), "n", digits: 0)
        put(id, "monitor_ctrlTab", Double(fired["ctrlTab"] ?? 0), "n", digits: 0)
        put(id, "monitor_zoom", Double(fired["zoom"] ?? 0), "n", digits: 0)
        let ok = allOK && fired["cmdK"] == 2 && fired["ctrlTab"] == 2 && fired["zoom"] == 2
        verdict(id, ok, "local monitor bat Cmd+K, Ctrl+Tab, Cmd+= o ca App va Guest (moi phim 2/2), trang khong nhan keydown; phim thuong van toi trang")
        window.close()
    }

    func cpuWindow(_ body: () async -> Void) async -> (app: Double, web: Double) {
        let a = Proc.cpuSnapshot()
        await body()
        return Proc.cpuPercent(from: a, to: Proc.cpuSnapshot())
    }

    func pushEvents(_ web: WKWebView, rate: Int, seconds: Double, batched: Bool) async -> Int {
        _ = await js(web, "__evReset(); return 0")
        let start = Proc.monotonic()
        var sent = 0
        var pending: [Int] = []
        var lastFlush = start
        let total = Int(Double(rate) * seconds)
        while sent < total {
            let now = Proc.monotonic()
            let due = min(total, Int((now - start) * Double(rate)))
            if batched {
                while sent < due { pending.append(sent); sent += 1 }
                if now - lastFlush >= 1.0 / 60, !pending.isEmpty {
                    web.evaluateJavaScript("__ev([\(pending.map(String.init).joined(separator: ","))])", completionHandler: nil)
                    pending.removeAll(keepingCapacity: true)
                    lastFlush = now
                }
            } else {
                while sent < due {
                    web.evaluateJavaScript("__ev([\(sent)])", completionHandler: nil)
                    sent += 1
                }
            }
            try? await Task.sleep(for: .microseconds(500))
        }
        if !pending.isEmpty {
            web.evaluateJavaScript("__ev([\(pending.map(String.init).joined(separator: ","))])", completionHandler: nil)
        }
        await sleep(600)
        return total
    }

    func recvReport(_ web: WKWebView, expected: Int) async -> SequenceReport {
        let arr = (await js(web, "return __s.recv") as? [Any]) ?? []
        return checkSequence(arr.compactMap { ($0 as? NSNumber)?.intValue }, expected: expected)
    }

    func s58() async {
        let id = "S5.8"
        let (web, _) = await makeWeb()
        showShell(webs: [web])
        await sleep(600)
        var lat: [Double] = []
        bridge.echoStamps.removeAll(keepingCapacity: true)
        let tInv = Proc.monotonic()
        let cpuInvoke = await cpuWindow {
            _ = await js(web, "return (await __invokes(10000)).length")
        }
        let invWall = Proc.monotonic() - tInv
        let st = bridge.echoStamps
        if st.count > 1 { lat = (1..<st.count).map { (st[$0] - st[$0 - 1]) * 1000 } }
        let s = summarize(lat)
        put(id, "invoke_wall_total", invWall * 1000, "ms", digits: 1)
        put(id, "invoke_mean_wall", invWall * 1000 / 10000, "ms", digits: 4)
        put(id, "invoke_received_native", Double(st.count), "n", digits: 0)
        put(id, "invoke_count", Double(lat.count + 1), "n", digits: 0)
        put(id, "invoke_p50", s.p50, "ms", digits: 4)
        put(id, "invoke_p95", s.p95, "ms", digits: 4)
        put(id, "invoke_p99", s.p99, "ms", digits: 4)
        put(id, "invoke_max", s.max, "ms", digits: 4)
        put(id, "invoke_cpu_app", cpuInvoke.app, "%")
        put(id, "invoke_cpu_web", cpuInvoke.web, "%")

        var sent200 = 0
        let cpu200 = await cpuWindow { sent200 = await pushEvents(web, rate: 200, seconds: 5, batched: false) }
        let r200 = await recvReport(web, expected: sent200)
        put(id, "push200_naive_cpu_app", cpu200.app, "%")
        put(id, "push200_naive_cpu_web", cpu200.web, "%")
        put(id, "push200_naive_lost", Double(r200.lost), "n", digits: 0)

        var sentB = 0
        let cpuB = await cpuWindow { sentB = await pushEvents(web, rate: 2000, seconds: 10, batched: true) }
        let rB = await recvReport(web, expected: sentB)
        put(id, "push2000_batch60_sent", Double(sentB), "n", digits: 0)
        put(id, "push2000_batch60_lost", Double(rB.lost), "n", digits: 0)
        put(id, "push2000_batch60_out_of_order", Double(rB.outOfOrder), "n", digits: 0)
        put(id, "push2000_batch60_cpu_app", cpuB.app, "%")
        put(id, "push2000_batch60_cpu_web", cpuB.web, "%")

        var sentN = 0
        let cpuN = await cpuWindow { sentN = await pushEvents(web, rate: 2000, seconds: 10, batched: false) }
        let rN = await recvReport(web, expected: sentN)
        put(id, "push2000_naive_sent", Double(sentN), "n", digits: 0)
        put(id, "push2000_naive_lost", Double(rN.lost), "n", digits: 0)
        put(id, "push2000_naive_out_of_order", Double(rN.outOfOrder), "n", digits: 0)
        put(id, "push2000_naive_cpu_app", cpuN.app, "%")
        put(id, "push2000_naive_cpu_web", cpuN.web, "%")

        var sB200 = 0
        let cpuB200 = await cpuWindow { sB200 = await pushEvents(web, rate: 200, seconds: 5, batched: true) }
        let rB200 = await recvReport(web, expected: sB200)
        put(id, "push200_batch60_cpu_app", cpuB200.app, "%")
        put(id, "push200_batch60_cpu_web", cpuB200.web, "%")
        put(id, "push200_batch60_lost", Double(rB200.lost), "n", digits: 0)

        let latOK = s.p50 <= 1 && s.p99 <= 5
        let evOK = rB.lost == 0 && rB.outOfOrder == 0 && cpuB200.app + cpuB200.web < 10
        verdict(id, latOK && evOK, "invoke (khoang cach 2 lan nhan o native = 1 vong JS-native-JS) p50 \(fmt(s.p50, 3))ms p99 \(fmt(s.p99, 3))ms; 2000 ev/s batch 60/s mat \(rB.lost), sai thu tu \(rB.outOfOrder); naive mat \(rN.lost); CPU 200ev/s batch app \(fmt(cpuB200.app, 1))% web \(fmt(cpuB200.web, 1))%")
        window.close()
    }
}
