import SwiftUI
import AppKit

public enum FieldKey: Sendable, Equatable {
    case up, down, pageUp, pageDown, submit, cancel

    public static func from(_ selector: Selector) -> FieldKey? {
        switch selector {
        case #selector(NSResponder.moveUp(_:)): .up
        case #selector(NSResponder.moveDown(_:)): .down
        case #selector(NSResponder.scrollPageUp(_:)), #selector(NSResponder.pageUp(_:)): .pageUp
        case #selector(NSResponder.scrollPageDown(_:)), #selector(NSResponder.pageDown(_:)): .pageDown
        case #selector(NSResponder.insertNewline(_:)): .submit
        case #selector(NSResponder.cancelOperation(_:)): .cancel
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
        f.font = TypeStyle.body.nsFont
        f.delegate = context.coordinator
        f.autoFocus = autoFocus
        f.setAccessibilityLabel(placeholder)
        return f
    }

    func updateNSView(_ f: FocusingTextField, context: Context) {
        context.coordinator.text = $text
        context.coordinator.onKey = onKey
        if f.stringValue != text { f.stringValue = text }
        f.textColor = palette.ink.nsColor
        f.placeholderAttributedString = NSAttributedString(string: placeholder, attributes: [
            .foregroundColor: palette.ink3.nsColor,
            .font: TypeStyle.body.nsFont,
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
        guard let key = FieldKey.from(selector) else { return false }
        return onKey(key)
    }
}

final class FocusingTextField: NSTextField {
    var autoFocus = false

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        guard autoFocus, let window else { return }
        DispatchQueue.main.async { [weak self] in
            guard let self, self.window === window else { return }
            window.makeFirstResponder(self)
        }
    }
}
