import WebKit

@MainActor
final class Bridge: NSObject, WKScriptMessageHandlerWithReply {
    var frames: [Int: Double] = [:]
    var badgeSources: [String] = []
    var echoCount = 0
    var echoStamps: [Double] = []

    func userContentController(
        _ userContentController: WKUserContentController,
        didReceive message: WKScriptMessage,
        replyHandler: @escaping @MainActor @Sendable (Any?, String?) -> Void
    ) {
        guard let body = message.body as? [String: Any], let op = body["op"] as? String else {
            replyHandler(nil, "bad")
            return
        }
        switch op {
        case "echo":
            echoCount += 1
            echoStamps.append(Proc.monotonic())
            replyHandler(body["i"], nil)
        case "frame":
            if let id = body["id"] as? Int { frames[id] = Proc.monotonic() }
            replyHandler(nil, nil)
        case "badge":
            badgeSources.append(body["src"] as? String ?? "?")
            replyHandler(nil, nil)
        default:
            replyHandler(nil, "unknown")
        }
    }
}

@MainActor
final class NavWaiter: NSObject, WKNavigationDelegate {
    var onCrash: (@MainActor () -> Void)?
    var crashedAt: Double?
    private var cont: CheckedContinuation<Bool, Never>?

    func waitFinish(timeout: Double = 8) async -> Bool {
        await withCheckedContinuation { c in
            cont = c
            Task { @MainActor [weak self] in
                try? await Task.sleep(for: .seconds(timeout))
                self?.cont?.resume(returning: false)
                self?.cont = nil
            }
        }
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        cont?.resume(returning: true)
        cont = nil
    }

    func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
        cont?.resume(returning: false)
        cont = nil
    }

    func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) {
        cont?.resume(returning: false)
        cont = nil
    }

    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
        crashedAt = Proc.monotonic()
        onCrash?()
    }
}

final class MaskedWebView: WKWebView {
    nonisolated(unsafe) var regions: [CGRect] = []

    override func hitTest(_ point: NSPoint) -> NSView? {
        let local = convert(point, from: superview)
        guard regions.contains(where: { $0.contains(local) }) else { return nil }
        return super.hitTest(point)
    }
}
