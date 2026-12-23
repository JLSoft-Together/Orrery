import SwiftUI
import AppKit

public enum FieldKey: Sendable, Equatable {
    case up, down, pageUp, pageDown, submit, cancel
    case left, right, altSubmit, forget, tab, backTab

    public static func from(_ selector: Selector) -> FieldKey? {
        from(selector, flags: [])
    }

    public static func from(_ selector: Selector, flags: NSEvent.ModifierFlags) -> FieldKey? {
        switch selector {
        case #selector(NSResponder.moveUp(_:)): .up
        case #selector(NSResponder.moveDown(_:)): .down
        case #selector(NSResponder.moveLeft(_:)): .left
        case #selector(NSResponder.moveRight(_:)): .right
        case #selector(NSResponder.scrollPageUp(_:)), #selector(NSResponder.pageUp(_:)): .pageUp
        case #selector(NSResponder.scrollPageDown(_:)), #selector(NSResponder.pageDown(_:)): .pageDown
        case #selector(NSResponder.insertNewline(_:)), #selector(NSResponder.insertNewlineIgnoringFieldEditor(_:)):
            flags.contains(.command) ? .altSubmit : .submit
        case Selector(("noop:")): flags.contains(.command) ? .altSubmit : nil
        case #selector(NSResponder.cancelOperation(_:)): .cancel
        case #selector(NSResponder.deleteBackward(_:)): flags.contains(.shift) ? .forget : nil
        case #selector(NSResponder.insertTab(_:)): .tab
        case #selector(NSResponder.insertBacktab(_:)): .backTab
        default: nil
        }
    }
}

struct KeyField: NSViewRepresentable {
    let placeholder: String
    @Binding var text: String
    let palette: Palette
    let autoFocus: Bool
    let onKey: (FieldKey) -> Bool
    var style: TypeStyle = .body
    var fieldID: String?
    var ring: DialogRing?

    func makeCoordinator() -> KeyFieldCoordinator {
        KeyFieldCoordinator(text: $text, onKey: onKey)
    }

    func makeNSView(context: Context) -> FocusingTextField {
        let f = FocusingTextField()
        f.isBordered = false
        f.drawsBackground = false
        f.focusRingType = .none
        f.isBezeled = false
        f.lineBreakMode = .byTruncatingTail
        f.usesSingleLineMode = true
        f.cell?.isScrollable = true
        f.font = style.nsFont
        f.delegate = context.coordinator
        f.autoFocus = autoFocus
        f.setAccessibilityLabel(placeholder)
        if let fieldID { f.identifier = NSUserInterfaceItemIdentifier(fieldID) }
        return f
    }

    func updateNSView(_ f: FocusingTextField, context: Context) {
        context.coordinator.text = $text
        context.coordinator.onKey = onKey
        if f.stringValue != text { f.stringValue = text }
        ring?.add(f)
        f.textColor = palette.ink.nsColor
        f.placeholderAttributedString = NSAttributedString(string: placeholder, attributes: [
            .foregroundColor: palette.ink3.nsColor,
            .font: style.nsFont,
        ])
    }
}

@MainActor
final class KeyFieldCoordinator: NSObject, NSTextFieldDelegate {
    var text: Binding<String>
    var onKey: (FieldKey) -> Bool

    init(text: Binding<String>, onKey: @escaping (FieldKey) -> Bool) {
        self.text = text
        self.onKey = onKey
    }

    func controlTextDidChange(_ note: Notification) {
        guard let f = note.object as? NSTextField else { return }
        text.wrappedValue = f.stringValue
    }

    func control(_ control: NSControl, textView: NSTextView, doCommandBy selector: Selector) -> Bool {
        let flags = NSApp.currentEvent?.modifierFlags.intersection(.deviceIndependentFlagsMask) ?? []
        if selector == Selector(("noop:")), NSApp.currentEvent?.keyCode != 36 { return false }
        guard let key = FieldKey.from(selector, flags: flags) else { return false }
        return onKey(key)
    }
}

final class FocusingTextField: NSTextField, DialogStopping {
    var autoFocus = false
    var stopEnabled: Bool { isEnabled && isEditable }
    var holdsFocus: Bool { currentEditor() != nil }
    var press: (() -> Void)? { nil }

    func takeFocus() {
        window?.makeFirstResponder(self)
    }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        guard autoFocus, let window else { return }
        DispatchQueue.main.async { [weak self] in
            guard let self, self.window === window else { return }
            window.makeFirstResponder(self)
        }
    }
}
