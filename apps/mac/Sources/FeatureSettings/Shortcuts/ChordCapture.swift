import SwiftUI
import AppKit
import OrreryBridge
import OrreryUI

struct ChordCaptureRepresentable: NSViewRepresentable {
    let active: Bool
    let capture: (UInt16, ChordMods) -> Void
    let blur: () -> Void

    func makeNSView(context: Context) -> ChordCaptureView { ChordCaptureView() }

    func updateNSView(_ v: ChordCaptureView, context: Context) {
        v.capture = capture
        v.blur = blur
        v.active = active
        if active { DispatchQueue.main.async { v.window?.makeFirstResponder(v) } }
    }
}

final class ChordCaptureView: NSView, KeyCapturing {
    var active = false
    var capturesKeys: Bool { active }
    var capture: (UInt16, ChordMods) -> Void = { _, _ in }
    var blur: () -> Void = {}

    override var acceptsFirstResponder: Bool { active }

    override func performKeyEquivalent(with event: NSEvent) -> Bool {
        guard active, window?.firstResponder === self else { return false }
        handle(event)
        return true
    }

    override func keyDown(with event: NSEvent) {
        guard active else { return super.keyDown(with: event) }
        handle(event)
    }

    override func resignFirstResponder() -> Bool {
        if active { DispatchQueue.main.async { [blur] in blur() } }
        return super.resignFirstResponder()
    }

    private func handle(_ event: NSEvent) {
        let f = event.modifierFlags.intersection(.deviceIndependentFlagsMask)
        var m: ChordMods = []
        if f.contains(.control) { m.insert(.control) }
        if f.contains(.option) { m.insert(.option) }
        if f.contains(.shift) { m.insert(.shift) }
        if f.contains(.command) { m.insert(.command) }
        capture(event.keyCode, m)
    }
}

struct ChordButton: View {
    @Environment(ThemeStore.self) private var theme
    let id: String
    let name: String
    let display: [String]
    let recording: Bool
    let start: () -> Void
    let capture: (UInt16, ChordMods) -> Void
    let stop: () -> Void

    var body: some View {
        let p = theme.palette
        ZStack {
            ChordCaptureRepresentable(active: recording, capture: capture, blur: stop)
            Button(action: start) {
                HStack(spacing: Space.xs) {
                    if recording {
                        KitText(L.s("shortcutsV109.press"), .small, tone: .accent)
                    } else {
                        ForEach(Array(display.enumerated()), id: \.offset) { _, k in KeyHint(k) }
                    }
                }
                .padding(.horizontal, Space.lg)
                .frame(minWidth: Size.chordField, minHeight: Size.button)
                .shapeChrome(KitShape.control, fill: p.surface, stroke: recording ? p.accent : p.line2, focused: recording)
            }
            .buttonStyle(.plain)
            .focusEffectDisabled()
            .kitFocusable(outline: KitShape.control, press: start)
            .accessibilityLabel(L.f("shortcutsV109.change", name))
            .accessibilityValue(display.joined(separator: " "))
            .kitID("keycapture", "shortcut-\(id)")
        }
        .fixedSize()
    }
}
