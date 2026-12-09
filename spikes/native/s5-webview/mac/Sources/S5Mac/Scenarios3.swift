import AppKit
import S5Core
import SwiftUI
import WebKit

struct Options {
    var only: Set<String> = []
    var out = "out"
    var hideSeconds = 300.0
    var profileSrc: String?
    var profileUUID: String?
}

extension Harness {
    func s59() async {
        let id = "S5.9"
        let (web, _) = await makeWeb()
        showShell(webs: [web])
        await sleep(600)
        let dpr = (await js(web, "return devicePixelRatio") as? Double) ?? 0
        let kids = Proc.allPids().filter { Proc.name($0).contains("WebKit") || Proc.name($0).contains("com.apple.Web") }
        putText(id, "webkit_procs", kids.map { "\(Proc.name($0)):\($0):resp=\(Proc.responsible($0).map(String.init) ?? "nil")" }.joined(separator: " | "))
        putText(id, "app_pid_and_web_pid", "\(getpid()) / \(webPid(web).map(String.init) ?? "nil")")
        put(id, "screens", Double(NSScreen.screens.count), "n", digits: 0)
        put(id, "backing_scale", Double(window.backingScaleFactor), "x", digits: 0)
        put(id, "page_devicePixelRatio", dpr, "x", digits: 0)
        verdict(id, nil, "may chi co \(NSScreen.screens.count) man (Retina \(window.backingScaleFactor)x): dpr trang khop backing scale, keo giua Retina va man ngoai 1x CHUA DO, can man ngoai de QA tay")
        window.close()
    }

    func s510(_ o: Options) async {
        let id = "S5.10"
        let base = Proc.totalBytes()
        let baseApp = Proc.appBytes()
        put(id, "baseline_total", mb(base), "MB", digits: 1)
        let container = showAppKit(size: NSSize(width: 1000, height: 700))
        await sleep(500)

        func add(_ web: WKWebView, _ x: CGFloat) {
            web.frame = NSRect(x: x, y: 0, width: 240, height: 700)
            container.addSubview(web)
        }
        func sample(_ label: String) async -> UInt64 {
            await sleep(3000)
            let t = Proc.totalBytes()
            put(id, "\(label)_total_delta", mb(t) - mb(base), "MB", digits: 1)
            put(id, "\(label)_app_process", mb(Proc.appBytes()), "MB", digits: 1)
            put(id, "\(label)_web_processes", mb(Proc.webBytes()), "MB", digits: 1)
            put(id, "\(label)_child_count", Double(Proc.children().count), "n", digits: 0)
            return t
        }

        var webs: [WKWebView] = []
        let tc = Proc.monotonic()
        let (app, _) = await makeWeb()
        put(id, "create_app_webview_until_load", (Proc.monotonic() - tc) * 1000, "ms")
        add(app, 0)
        webs.append(app)
        let oneApp = await sample("1app")

        let tg = Proc.monotonic()
        let (g1, _) = await makeWeb(html: Page.html(title: "g1", color: "#1a9d5b"))
        put(id, "create_guest_webview_until_load", (Proc.monotonic() - tg) * 1000, "ms")
        add(g1, 250)
        webs.append(g1)
        _ = await sample("1app_1guest")

        for i in 2...3 {
            let (g, _) = await makeWeb(html: Page.html(title: "g\(i)", color: "#d97706"))
            add(g, CGFloat(250 * i))
            webs.append(g)
        }
        let peak = await sample("1app_3guest")

        for w in webs { w.isHidden = true }
        let hideSamples = [0.0, 60, 120, 300].filter { $0 <= o.hideSeconds }
        var last = 0.0
        let cpuHide0 = Proc.cpuSnapshot()
        for t in hideSamples {
            await sleep((t - last) * 1000)
            last = t
            let tot = Proc.totalBytes()
            put(id, "hidden_\(Int(t))s_total_delta", mb(tot) - mb(base), "MB", digits: 1)
        }
        let hideCpu = Proc.cpuPercent(from: cpuHide0, to: Proc.cpuSnapshot())
        put(id, "hidden_cpu_app_one_core", hideCpu.app, "%")
        put(id, "hidden_cpu_web_one_core", hideCpu.web, "%")

        for w in webs {
            w.stopLoading()
            w.navigationDelegate = nil
            w.configuration.userContentController.removeScriptMessageHandler(forName: "bridge", contentWorld: .page)
            w.removeFromSuperview()
        }
        webs.removeAll()
        keep.removeAll()
        window.close()
        window = nil
        await sleep(8000)
        let after = Proc.totalBytes()
        let back = peak > base ? Double(peak - min(max(after, base), peak)) / Double(peak - base) : 0
        put(id, "after_destroy_total_delta", mb(after) - mb(base), "MB", digits: 1)
        put(id, "after_destroy_app_delta", mb(Proc.appBytes()) - mb(baseApp), "MB", digits: 1)
        put(id, "returned_fraction", back * 100, "%", digits: 1)
        put(id, "after_destroy_child_count", Double(Proc.children().count), "n", digits: 0)
        let oneAppMB = mb(oneApp) - mb(base)
        verdict(id, oneAppMB <= 150 && back >= 0.8, "1 webview App +\(fmt(oneAppMB, 1))MB tong; sau destroy tra lai \(fmt(back * 100, 1))% (muc tieu <=150MB va >=80%); phep do = footprint app + moi process con cua app (responsibility pid)")
    }

    func s511() async {
        let id = "S5.11"
        let (web, nav) = await makeWeb()
        showShell(webs: [web])
        await sleep(800)
        guard let pid = webPid(web) else {
            verdict(id, nil, "khong lay duoc pid WebContent")
            window.close()
            return
        }
        putText(id, "webcontent_pid", "\(pid)")
        var uiAt = 0.0
        nav.onCrash = { [self] in
            model.crashed = true
            uiAt = Proc.monotonic()
        }
        let t0 = Proc.monotonic()
        kill(pid, SIGKILL)
        for _ in 0..<200 where nav.crashedAt == nil { await sleep(10) }
        guard let at = nav.crashedAt else {
            verdict(id, false, "khong co event DidTerminate sau 2s")
            window.close()
            return
        }
        put(id, "kill_to_terminate_event", (at - t0) * 1000, "ms")
        put(id, "event_to_error_layer_flag", (uiAt - at) * 1000, "ms")
        await sleep(200)
        let tr = Proc.monotonic()
        model.crashed = false
        web.loadHTMLString(Page.html(), baseURL: Page.origin)
        let okLoad = await nav.waitFinish()
        let reload = (Proc.monotonic() - tr) * 1000
        let alive = (await js(web, "return document.title") as? String) == "app"
        put(id, "reload_until_load", reload, "ms")
        putText(id, "new_pid", "\(webPid(web).map(String.init) ?? "?")")
        verdict(id, okLoad && alive, "kill -9 WebContent: event \(fmt((at - t0) * 1000, 1))ms, lop loi bat \(fmt((uiAt - at) * 1000, 2))ms sau event, reload \(fmt(reload, 0))ms, app khong crash")
        window.close()
    }

    func s512(_ o: Options) async {
        let id = "S5.12"
        let fm = FileManager.default
        let bundle = Bundle.main.bundleIdentifier ?? "x"
        let uuid = UUID(uuidString: o.profileUUID ?? "") ?? UUID()
        let dstRoot = fm.homeDirectoryForCurrentUser.appendingPathComponent("Library/WebKit/\(bundle)/WebsiteDataStore/\(uuid.uuidString.lowercased())")
        var copied = false
        if let src = o.profileSrc, !fm.fileExists(atPath: dstRoot.path) {
            try? fm.createDirectory(at: dstRoot.deletingLastPathComponent(), withIntermediateDirectories: true)
            copied = (try? fm.copyItem(atPath: src, toPath: dstRoot.path)) != nil
        }
        putText(id, "profile_copy", o.profileSrc == nil ? "no-src" : (copied ? "copied" : "exists-or-failed"))

        let store = WKWebsiteDataStore(forIdentifier: uuid)
        var theme: String?
        var n = -1
        var foundPort = 0
        for port in [4317, 4399, 4419, 12049] {
            let (web, _) = await makeWeb(html: "<!doctype html><title>p</title>", base: URL(string: "http://127.0.0.1:\(port)/"), store: store)
            showShell(webs: [web])
            await sleep(400)
            let t = await js(web, "return localStorage.getItem('ccm.theme')") as? String
            let c = (await js(web, "return localStorage.length") as? Int) ?? -1
            window.close()
            if let t {
                theme = t
                n = c
                foundPort = port
                break
            }
        }
        putText(id, "ccm.theme", theme ?? "null")
        put(id, "origin_port_matched", Double(foundPort), "port", digits: 0)
        put(id, "localStorage_keys", Double(n), "n", digits: 0)

        let probe = UUID()
        let s1 = WKWebsiteDataStore(forIdentifier: probe)
        let (a, _) = await makeWeb(html: "<!doctype html><title>a</title>", base: Page.origin, store: s1)
        _ = await js(a, "localStorage.setItem('ccm.probe','kept'); return 0")
        a.stopLoading()
        keep.removeAll()
        await sleep(500)
        let (b, _) = await makeWeb(html: "<!doctype html><title>b</title>", base: Page.origin, store: WKWebsiteDataStore(forIdentifier: probe))
        let kept = await js(b, "return localStorage.getItem('ccm.probe')") as? String
        putText(id, "same_store_new_webview_reads", kept ?? "null")
        let storeIDs = await WKWebsiteDataStore.allDataStoreIdentifiers
        putText(id, "known_store_identifiers", "\(storeIDs.count)")
        try? await WKWebsiteDataStore.remove(forIdentifier: probe)
        try? await WKWebsiteDataStore.remove(forIdentifier: uuid)

        verdict(id, theme != nil, theme != nil
            ? "doc duoc localStorage['ccm.theme']=\(theme!) cua origin 127.0.0.1:\(foundPort) tu ban sao profile (shell-webview 4.1.x); WKWebsiteDataStore(forIdentifier:) dung lai du lieu giua cac webview (probe=\(kept ?? "null"))"
            : "khong doc duoc ccm.theme tu ban sao (copy=\(copied)); probe cung store=\(kept ?? "null")")
    }

    func s514() async {
        let id = "S5.14"
        let flag = "window.__ccmShell = {native: {badge: true}};"
        bridge.badgeSources.removeAll()
        let (a, _) = await makeWeb(html: Page.html(title: "on"), userScripts: [flag])
        let withFlag = bridge.badgeSources.count
        let (b, _) = await makeWeb(html: Page.html(title: "off"))
        let withoutFlag = bridge.badgeSources.count - withFlag
        _ = (a, b)
        put(id, "badge_posts_when_native_flag_on", Double(withFlag), "n", digits: 0)
        put(id, "badge_posts_when_flag_off", Double(withoutFlag), "n", digits: 0)
        verdict(id, withFlag == 0 && withoutFlag == 1, "co che WKUserScript atDocumentStart dat __ccmShell.native.badge chay dung (on=0, off=1 nguon); kiem voi App.vue that o WP-07.5")
    }
}
