import AppKit
import S5Core
import SwiftUI
import WebKit

struct Metric {
    let scenario: String
    let name: String
    let value: String
    let unit: String
}

struct Verdict {
    let scenario: String
    let status: String
    let note: String
}

@MainActor
final class Harness {
    var window: NSWindow!
    let model = ShellModel()
    let bridge = Bridge()
    var metrics: [Metric] = []
    var verdicts: [Verdict] = []
    var keep: [AnyObject] = []

    func put(_ s: String, _ name: String, _ v: Double, _ unit: String, digits: Int = 3) {
        metrics.append(Metric(scenario: s, name: name, value: fmt(v, digits), unit: unit))
        print("\(s) \(name) = \(fmt(v, digits)) \(unit)")
    }

    func putText(_ s: String, _ name: String, _ v: String) {
        metrics.append(Metric(scenario: s, name: name, value: v, unit: ""))
        print("\(s) \(name) = \(v)")
    }

    func verdict(_ s: String, _ ok: Bool?, _ note: String) {
        let st = ok == nil ? "CHUA DO" : (ok! ? "DAT" : "KHONG DAT")
        verdicts.append(Verdict(scenario: s, status: st, note: note))
        print("\(s) VERDICT \(st): \(note)")
    }

    func makeWeb(
        html: String? = nil,
        base: URL? = nil,
        store: WKWebsiteDataStore? = nil,
        masked: Bool = false,
        userScripts: [String] = []
    ) async -> (WKWebView, NavWaiter) {
        let cfg = WKWebViewConfiguration()
        cfg.websiteDataStore = store ?? .nonPersistent()
        cfg.userContentController.addScriptMessageHandler(bridge, contentWorld: .page, name: "bridge")
        for s in userScripts {
            cfg.userContentController.addUserScript(WKUserScript(source: s, injectionTime: .atDocumentStart, forMainFrameOnly: true))
        }
        let frame = NSRect(x: 0, y: 0, width: 600, height: 600)
        let web: WKWebView = masked ? MaskedWebView(frame: frame, configuration: cfg) : WKWebView(frame: frame, configuration: cfg)
        let nav = NavWaiter()
        web.navigationDelegate = nav
        keep.append(nav)
        web.loadHTMLString(html ?? Page.html(), baseURL: base ?? Page.origin)
        _ = await nav.waitFinish()
        return (web, nav)
    }

    func showShell(webs: [WKWebView], size: NSSize = NSSize(width: 1200, height: 760)) {
        model.webs = webs
        model.splitter = 300
        let hosting = NSHostingView(rootView: ShellView(model: model))
        window?.orderOut(nil)
        let w = NSWindow(contentRect: NSRect(origin: NSPoint(x: 60, y: 60), size: size), styleMask: [.titled, .resizable, .closable], backing: .buffered, defer: false)
        w.isReleasedWhenClosed = false
        w.contentView = hosting
        w.makeKeyAndOrderFront(nil)
        NSApp.activate()
        window = w
    }

    func showAppKit(size: NSSize = NSSize(width: 1200, height: 760)) -> NSView {
        window?.orderOut(nil)
        let w = NSWindow(contentRect: NSRect(origin: NSPoint(x: 60, y: 60), size: size), styleMask: [.titled, .resizable, .closable], backing: .buffered, defer: false)
        w.isReleasedWhenClosed = false
        let c = NSView(frame: NSRect(origin: .zero, size: size))
        w.contentView = c
        w.makeKeyAndOrderFront(nil)
        NSApp.activate()
        window = w
        return c
    }

    func sleep(_ ms: Double) async {
        try? await Task.sleep(for: .milliseconds(ms))
    }

    func js(_ web: WKWebView, _ src: String) async -> Any? {
        try? await web.callAsyncJavaScript(src, arguments: [:], in: nil, contentWorld: .page)
    }

    func webLayoutRect(_ web: WKWebView) -> CGRect {
        web.convert(web.bounds, to: nil)
    }

    func webPid(_ web: WKWebView) -> pid_t? {
        (web.value(forKey: "_webProcessIdentifier") as? NSNumber).map { pid_t($0.int32Value) }
    }

    func key(_ chars: String, code: UInt16, flags: NSEvent.ModifierFlags = []) -> NSEvent {
        NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: flags,
            timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber,
            context: nil, characters: chars, charactersIgnoringModifiers: chars,
            isARepeat: false, keyCode: code
        )!
    }

    func sendKeyPair(_ chars: String, code: UInt16, flags: NSEvent.ModifierFlags = []) {
        NSApp.sendEvent(key(chars, code: code, flags: flags))
        let up = NSEvent.keyEvent(
            with: .keyUp, location: .zero, modifierFlags: flags,
            timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber,
            context: nil, characters: chars, charactersIgnoringModifiers: chars,
            isARepeat: false, keyCode: code
        )!
        NSApp.sendEvent(up)
    }

    func findSubview<T: NSView>(_ root: NSView, _ type: T.Type) -> T? {
        if let t = root as? T { return t }
        for s in root.subviews { if let f = findSubview(s, type) { return f } }
        return nil
    }

    func isInside(_ v: NSView?, _ root: NSView) -> Bool {
        var cur = v
        while let c = cur { if c === root { return true }; cur = c.superview }
        return false
    }
}
