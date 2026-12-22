import AppKit

final class EditorTextView: NSTextView {
    var grouper = UndoGrouper()
    let history = UndoManager()
    private var groupOpen = false
    private var applyingHistory = false
    private var settingMarked = false
    var onHistory: () -> Void = {}
    var onSave: () -> Bool = { false }
    var onGoto: ((Bool) -> Void)?
    var onBlur: () -> Void = {}
    var onWindowResign: () -> Void = {}
    private weak var lastWindow: NSWindow?
    private var wantsFocus = false

    override var undoManager: UndoManager? { history }

    func configureHistory() {
        history.groupsByEvent = false
        history.levelsOfUndo = UndoGrouper.maxGroups
    }

    func resetHistory() {
        closeGroup()
        history.removeAllActions()
        grouper.reset()
    }

    private func closeGroup() {
        guard groupOpen else { return }
        history.endUndoGrouping()
        groupOpen = false
    }

    override func shouldChangeText(in range: NSRange, replacementString: String?) -> Bool {
        if !applyingHistory {
            let start = grouper.startsGroup(
                location: range.location, oldLength: range.length,
                newLength: (replacementString ?? "").utf16.count, marked: hasMarkedText() || settingMarked
            )
            if start || !groupOpen {
                closeGroup()
                history.beginUndoGrouping()
                groupOpen = true
            }
        }
        return super.shouldChangeText(in: range, replacementString: replacementString)
    }

    override func didChangeText() {
        super.didChangeText()
        if !hasMarkedText(), grouper.composing { grouper.endComposition() }
    }

    override func setMarkedText(_ string: Any, selectedRange: NSRange, replacementRange: NSRange) {
        settingMarked = true
        super.setMarkedText(string, selectedRange: selectedRange, replacementRange: replacementRange)
        settingMarked = false
    }

    private func replayHistory(_ step: () -> Void) {
        closeGroup()
        grouper.reset()
        applyingHistory = true
        step()
        applyingHistory = false
        onHistory()
    }

    @objc func undo(_ sender: Any?) { replayHistory { if history.canUndo { history.undo() } } }
    @objc func redo(_ sender: Any?) { replayHistory { if history.canRedo { history.redo() } } }

    override func validateUserInterfaceItem(_ item: any NSValidatedUserInterfaceItem) -> Bool {
        if item.action == #selector(undo(_:)) { return groupOpen || history.canUndo }
        if item.action == #selector(redo(_:)) { return history.canRedo }
        return super.validateUserInterfaceItem(item)
    }

    override func insertNewline(_ sender: Any?) {
        guard !hasMarkedText() else { return super.insertNewline(sender) }
        let sel = selectedRange()
        insertText(EditorIndent.newline(string as NSString, caret: sel.location), replacementRange: sel)
    }

    override func insertTab(_ sender: Any?) {
        guard !hasMarkedText() else { return super.insertTab(sender) }
        insertText(EditorIndent.tab, replacementRange: selectedRange())
    }

    override func moveToBeginningOfLine(_ sender: Any?) { smartHome() }
    override func moveToLeftEndOfLine(_ sender: Any?) { smartHome() }

    private func smartHome() {
        let sel = selectedRange()
        let target = EditorIndent.smartHome(string as NSString, caret: sel.location)
        setSelectedRange(NSRange(location: target, length: 0))
        scrollRangeToVisible(NSRange(location: target, length: 0))
    }

    func requestFocus() {
        guard let window else {
            wantsFocus = true
            return
        }
        wantsFocus = false
        window.makeFirstResponder(self)
    }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        guard let window else { return }
        if lastWindow !== window {
            let center = NotificationCenter.default
            if let lastWindow { center.removeObserver(self, name: NSWindow.didResignKeyNotification, object: lastWindow) }
            center.addObserver(self, selector: #selector(windowResigned), name: NSWindow.didResignKeyNotification, object: window)
            lastWindow = window
        }
        guard wantsFocus else { return }
        RunLoop.main.perform(inModes: [.common]) { [weak self] in
            MainActor.assumeIsolated {
                guard let self, self.wantsFocus else { return }
                self.requestFocus()
            }
        }
    }

    override func viewWillMove(toWindow newWindow: NSWindow?) {
        if newWindow == nil, let window, window.firstResponder === self { onBlur() }
        super.viewWillMove(toWindow: newWindow)
    }

    @objc private func windowResigned() { onWindowResign() }

    override func resignFirstResponder() -> Bool {
        let ok = super.resignFirstResponder()
        if ok { onBlur() }
        return ok
    }

    override func keyDown(with event: NSEvent) {
        if event.keyCode == 111, let onGoto, !hasMarkedText() {
            onGoto(!event.modifierFlags.contains(.shift))
            return
        }
        super.keyDown(with: event)
    }

    override func performKeyEquivalent(with event: NSEvent) -> Bool {
        let mods = event.modifierFlags.intersection([.command, .control, .option, .shift])
        if mods == .command, event.charactersIgnoringModifiers?.lowercased() == "s", window?.firstResponder === self { return onSave() }
        return super.performKeyEquivalent(with: event)
    }
}
