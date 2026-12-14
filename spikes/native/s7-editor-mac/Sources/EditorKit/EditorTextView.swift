import AppKit

final class EditorTextView: NSTextView {
    var onDidChange: (() -> Void)?
    weak var editor: EditorView?

    override func didChangeText() {
        super.didChangeText()
        onDidChange?()
    }

    override func insertText(_ string: Any, replacementRange: NSRange) {
        if let editor, editor.cursors.isActive, !hasMarkedText() {
            let s = (string as? String) ?? (string as? NSAttributedString)?.string ?? ""
            editor.typeAtCursors(s)
            return
        }
        super.insertText(string, replacementRange: replacementRange)
    }

    override func deleteBackward(_ sender: Any?) {
        if let editor, editor.cursors.isActive {
            editor.backspaceAtCursors()
            return
        }
        super.deleteBackward(sender)
    }

    override func mouseDown(with event: NSEvent) {
        guard let editor else { return super.mouseDown(with: event) }
        if event.modifierFlags.contains(.command) {
            let p = convert(event.locationInWindow, from: nil)
            let idx = characterIndexForInsertion(at: p)
            if !editor.cursors.isActive { editor.cursors.set([selectedRange()]) }
            editor.cursors.add(NSRange(location: idx, length: 0))
            editor.caretOverlay.needsDisplay = true
            return
        }
        editor.cursors.clear()
        editor.caretOverlay.needsDisplay = true
        super.mouseDown(with: event)
    }

    override func keyDown(with event: NSEvent) {
        if event.keyCode == 53, let editor, editor.cursors.isActive {
            editor.cursors.clear()
            editor.caretOverlay.needsDisplay = true
            return
        }
        super.keyDown(with: event)
    }
}
