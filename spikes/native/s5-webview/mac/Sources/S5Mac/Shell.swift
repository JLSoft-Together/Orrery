import AppKit
import Observation
import SwiftUI
import WebKit

@MainActor @Observable
final class ShellModel {
    var splitter: CGFloat = 300
    var overlay = false
    var overlayTaps = 0
    var crashed = false
    var text = ""
    var webs: [WKWebView] = []
}

struct WebHolder: NSViewRepresentable {
    let view: WKWebView

    func makeNSView(context: Context) -> WKWebView { view }
    func updateNSView(_ nsView: WKWebView, context: Context) {}
}

struct PaletteView: View {
    let model: ShellModel

    var body: some View {
        ZStack {
            Color.black.opacity(0.25)
                .contentShape(Rectangle())
                .onTapGesture { model.overlayTaps += 1 }
            ScrollView {
                VStack(spacing: 4) {
                    ForEach(0..<200, id: \.self) { i in
                        Text("item \(i)").frame(maxWidth: .infinity).padding(6)
                    }
                }
            }
            .frame(width: 420, height: 300)
            .background(.regularMaterial)
            .onTapGesture { model.overlayTaps += 1000 }
        }
    }
}

struct ShellView: View {
    let model: ShellModel

    var body: some View {
        ZStack {
            HStack(spacing: 0) {
                VStack {
                    TextField("native", text: Bindable(model).text)
                    Spacer()
                }
                .padding(8)
                .frame(width: model.splitter)
                .background(Color.gray.opacity(0.25))
                ForEach(Array(model.webs.enumerated()), id: \.offset) { _, w in
                    WebHolder(view: w)
                }
            }
            if model.crashed {
                Color.red.opacity(0.8).overlay(Text("crashed").foregroundStyle(.white))
            }
            if model.overlay { PaletteView(model: model) }
        }
    }
}

@MainActor
final class Ticker: NSObject {
    private var link: CADisplayLink?
    private var cont: CheckedContinuation<Void, Never>?
    private var t0 = 0.0
    private var last = 0.0
    private var n = 0
    private var seconds = 0.0
    private var body: ((Int, Double) -> Void)?
    private(set) var deltas: [Double] = []
    private(set) var workMs: [Double] = []

    func run(view: NSView, seconds: Double, body: @escaping (Int, Double) -> Void) async {
        self.seconds = seconds
        self.body = body
        deltas = []
        workMs = []
        n = 0
        t0 = 0
        last = 0
        let l = view.displayLink(target: self, selector: #selector(tick(_:)))
        l.preferredFrameRateRange = CAFrameRateRange(minimum: 60, maximum: 60, preferred: 60)
        l.add(to: .main, forMode: .common)
        link = l
        await withCheckedContinuation { cont = $0 }
    }

    @objc private func tick(_ l: CADisplayLink) {
        let now = Proc.monotonic()
        if t0 == 0 { t0 = now }
        if last != 0 { deltas.append((now - last) * 1000) }
        last = now
        let elapsed = now - t0
        if elapsed >= seconds {
            l.invalidate()
            link = nil
            cont?.resume()
            cont = nil
            return
        }
        let w0 = Proc.monotonic()
        body?(n, elapsed)
        workMs.append((Proc.monotonic() - w0) * 1000)
        n += 1
    }
}
