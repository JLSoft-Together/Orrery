import SwiftUI
import AppKit

public enum KeyCaptureState: Sendable, Equatable {
    case idle, recording
    case conflict(String)
    case blocked(String)
}

public enum KeyChord {
    static let named: [UInt16: String] = [
        36: "↩", 76: "↩", 48: "\t", 49: "space", 51: "⌫", 117: "⌦", 123: "←", 124: "→", 125: "↓", 126: "↑",
        115: "home", 119: "end", 116: "pgup", 121: "pgdn", 122: "F1", 120: "F2", 99: "F3", 118: "F4", 96: "F5", 97: "F6", 98: "F7", 100: "F8", 101: "F9", 109: "F10", 103: "F11", 111: "F12",
    ]

    public static func shortcut(keyCode: UInt16, characters: String?, flags: NSEvent.ModifierFlags) -> Shortcut? {
        var mods: Mods = []
        let f = flags.intersection(.deviceIndependentFlagsMask)
        if f.contains(.command) { mods.insert(.command) }
        if f.contains(.control) { mods.insert(.control) }
        if f.contains(.option) { mods.insert(.option) }
        if f.contains(.shift) { mods.insert(.shift) }
        if let name = named[keyCode] { return Shortcut(name, mods) }
        guard let c = characters?.lowercased(), c.count == 1, let scalar = c.unicodeScalars.first, scalar.value >= 32 else { return nil }
        return Shortcut(c, mods)
    }

    public static func isCancel(keyCode: UInt16, flags: NSEvent.ModifierFlags) -> Bool {
        keyCode == 53 && flags.intersection(.deviceIndependentFlagsMask).isEmpty
    }
}

public struct KeyCaptureModel: Sendable, Equatable {
    public var state: KeyCaptureState = .idle
    public var value: Shortcut?

    public init(value: Shortcut? = nil) {
        self.value = value
    }

    public mutating func start() { state = .recording }
    public mutating func cancel() { state = .idle }

    public mutating func capture(_ s: Shortcut, reserved: (Shortcut) -> String?, conflict: (Shortcut) -> String?) {
        if let why = reserved(s) { state = .blocked(why); return }
        if let with = conflict(s) { state = .conflict(with); return }
        value = s
        state = .idle
    }
}

public struct KeyCapture: View {
    @Environment(ThemeStore.self) private var theme
    @State private var model: KeyCaptureModel
    let label: String
    let id: String
    let reserved: (Shortcut) -> String?
    let conflict: (Shortcut) -> String?
    let onChange: (Shortcut) -> Void

    public init(_ label: String, id: String, value: Shortcut?, reserved: @escaping (Shortcut) -> String? = { _ in nil }, conflict: @escaping (Shortcut) -> String? = { _ in nil }, onChange: @escaping (Shortcut) -> Void) {
        self.label = label
        self.id = id
        self.reserved = reserved
        self.conflict = conflict
        self.onChange = onChange
        self._model = State(initialValue: KeyCaptureModel(value: value))
    }

    private var message: String? {
        switch model.state {
        case .recording: L.s("keycapture.recording")
        case .conflict(let with): L.f("keycapture.conflict", with)
        case .blocked(let why): L.f("keycapture.blocked", why)
        case .idle: nil
        }
    }

    public var body: some View {
        let p = theme.palette
        let recording = model.state == .recording
        VStack(alignment: .leading, spacing: Space.xs) {
            ZStack {
                CaptureRepresentable(active: recording) { s in
                    model.capture(s, reserved: reserved, conflict: conflict)
                    if model.state == .idle, let v = model.value { onChange(v) }
                    announce()
                } cancel: {
                    model.cancel()
                }
                Button {
                    model.start()
                    announce()
                } label: {
                    HStack(spacing: Space.md) {
                        KitIcon(.keyboard, size: .md, tone: .tertiary)
                        KitText(recording ? L.s("keycapture.press") : (model.value?.display ?? L.s("keycapture.none")), .mono, tone: recording ? .accent : .primary)
                    }
                    .padding(.horizontal, Space.lg)
                    .frame(height: Size.button)
                    .shapeChrome(KitShape.control, fill: p.surface, stroke: recording ? p.accent : p.line2, focused: recording)
                }
                .buttonStyle(.plain)
                .focusEffectDisabled()
            }
            .fixedSize()
            if let message {
                KitText(message, .caption, tone: recording ? .tertiary : .status(.error), lines: 2)
            }
        }
        .accessibilityElement(children: .combine)
        .accessibilityLabel(label)
        .accessibilityValue(model.value?.display ?? L.s("keycapture.none"))
        .kitID("keycapture", id)
    }

    private func announce() {
        guard let message else { return }
        NSAccessibility.post(element: NSApp as Any, notification: .announcementRequested, userInfo: [.announcement: message, .priority: NSAccessibilityPriorityLevel.high.rawValue])
    }
}

struct CaptureRepresentable: NSViewRepresentable {
    let active: Bool
    let capture: (Shortcut) -> Void
    let cancel: () -> Void

    func makeNSView(context: Context) -> CaptureView { CaptureView() }

    func updateNSView(_ v: CaptureView, context: Context) {
        v.capture = capture
        v.cancel = cancel
        v.active = active
        if active { DispatchQueue.main.async { v.window?.makeFirstResponder(v) } }
    }
}

final class CaptureView: NSView {
    var active = false
    var capture: (Shortcut) -> Void = { _ in }
    var cancel: () -> Void = {}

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

    private func handle(_ event: NSEvent) {
        if KeyChord.isCancel(keyCode: event.keyCode, flags: event.modifierFlags) { cancel(); return }
        if let s = KeyChord.shortcut(keyCode: event.keyCode, characters: event.charactersIgnoringModifiers, flags: event.modifierFlags) { capture(s) }
    }
}
