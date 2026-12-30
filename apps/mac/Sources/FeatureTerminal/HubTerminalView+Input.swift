import AppKit
import SwiftTerm
import OrreryBridge

extension HubTerminalView {
    func cellSize() -> CGSize? {
        let d = terminalDimensions
        guard d.cols > 0, d.rows > 0, bounds.width > 0 else { return nil }
        let opt = getOptimalFrameSize()
        let scroller = subviews.compactMap { $0 as? NSScroller }.first { !$0.isHidden && $0.scrollerStyle == .legacy }
        let usable = opt.width - (scroller?.frame.width ?? 0)
        guard usable > 0, opt.height > 0 else { return nil }
        return CGSize(width: usable / CGFloat(d.cols), height: opt.height / CGFloat(d.rows))
    }

    func geometry() -> TermGeometry? {
        guard let snap = terminalContentSnapshot(region: .viewport), let first = snap.rows.first, let size = cellSize() else { return nil }
        return TermGeometry(cellW: size.width, cellH: size.height, topAbs: first.absoluteRow, rows: snap.rows.count, cols: snap.dimensions.cols)
    }

    func linkHit(window point: NSPoint) -> TermLinkHit? {
        linkHit(local: convert(point, from: nil))
    }

    func linkHit(local p: NSPoint) -> TermLinkHit? {
        guard bounds.contains(p), let size = cellSize(), let snap = terminalContentSnapshot(region: .viewport) else { return nil }
        let row = Int(((bounds.maxY - p.y) / size.height).rounded(.down))
        let col = Int((p.x / size.width).rounded(.down))
        return TermLinks.hit(rows: snap.rows.map(TermRow.init), rowIndex: row, col: col, cwd: cwd)
    }

    func updateHover(window point: NSPoint?, command: Bool) {
        defer { syncLinkCursor() }
        guard command, let point else { return clearHover() }
        let p = convert(point, from: nil)
        guard bounds.contains(p), let size = cellSize() else { return clearHover() }
        let key = [Int(((bounds.maxY - p.y) / size.height).rounded(.down)), Int((p.x / size.width).rounded(.down)), cwd?.hashValue ?? 0]
        guard key != hoverKey else { return }
        hoverKey = key
        let hit = linkHit(local: p)
        hover = hit
        overlay.hover = hit?.spans ?? []
    }

    func syncLinkCursor() {
        let on = hover != nil
        guard on != linkCursor else { return }
        linkCursor = on
        (on ? NSCursor.pointingHand : NSCursor.iBeam).set()
    }

    func clearHover() {
        guard hover != nil || !hoverKey.isEmpty else { return }
        hover = nil
        hoverKey = []
        overlay.hover = []
    }

    func copyText() -> String? {
        guard let sel = getSelection(), !sel.isEmpty else { return nil }
        return TermLinksBridge.joinWrapped(sel, cols: terminalDimensions.cols)
    }

    func keyContext(_ event: NSEvent) -> TermKeyContext {
        var c = TermKeyContext()
        c.parked = parked
        c.isShell = isShell
        c.agentInside = asksAgent(event) && agentInside
        c.marksOn = true
        c.canHistory = onHistory != nil
        c.composing = hasMarkedText()
        if event.modifierFlags.contains(.command) {
            c.hasSelection = getSelection() != nil
            c.clipboardImage = TermKeys.hasImage(NSPasteboard.general.types ?? [])
        }
        return c
    }

    @discardableResult
    func handlePolicyKey(_ event: NSEvent) -> Bool {
        run(TermKeys.decide(TermKeyInput(event), keyContext(event)))
    }

    @discardableResult
    func run(_ action: TermKeyAction) -> Bool {
        switch action {
        case .pass: return false
        case .swallow: return true
        case .wake:
            onWake?()
            return true
        case .send(let bytes):
            send(source: self, data: bytes[...])
            if bytes == TermKeys.agentImagePaste { onAgentPaste?() }
            return true
        case .bookmarkToggle:
            if let line = currentLine() { toggleBookmark(line: line) }
            return true
        case .bookmarkJump(let dir):
            jump(lines: anchoredLines(marks.bookmarks.map { ($0.line, $0.hash) }), dir: dir)
            return true
        case .markJump(let dir):
            return jump(lines: anchoredLines(marks.commands.map { ($0.line, $0.hash) }), dir: dir)
        case .history:
            guard let onHistory else { return false }
            onHistory()
            return true
        case .find:
            showFind()
            return true
        case .copy:
            copy(self)
            return true
        }
    }

    func runLine(_ text: String) -> TerminalRegistry.CommandRun {
        guard let line = CmdHistRules.runnable(text) else { return .multiline }
        if let block = CommandGate.run(commandFacts) { return TerminalRegistry.CommandRun(block) }
        guard let pane else { return .unavailable }
        pane.input(Array(line.utf8) + [13])
        return .ran
    }

    var commandFacts: CommandFacts {
        let scan = self.prompt.current
        return CommandFacts(
            shell: isShell,
            live: isLive,
            normalBuffer: terminalContentSnapshot(region: .viewport)?.bufferKind == .normal,
            running: marks.running != nil,
            integrated: scan.integrated,
            atPrompt: scan.atPrompt
        )
    }

    func showFind() {
        let item = NSMenuItem()
        item.tag = Int(NSFindPanelAction.showFindPanel.rawValue)
        performFindPanelAction(item)
    }

    func currentLine() -> Int? {
        guard let snap = terminalContentSnapshot(region: .viewport), let first = snap.rows.first else { return nil }
        return snap.liveTopRow == first.absoluteRow ? snap.cursorRow : first.absoluteRow
    }

    @discardableResult
    func jump(lines: [Int], dir: Int) -> Bool {
        guard let snap = terminalContentSnapshot(region: .viewport), snap.bufferKind == .normal, let first = snap.rows.first else { return false }
        guard let target = TermMarkNav.target(lines: lines.filter { $0 >= 0 }, top: first.absoluteRow, rows: snap.rows.count, dir: dir) else { return false }
        let delta = target - first.absoluteRow
        if delta < 0 { scrollUp(lines: -delta) } else if delta > 0 { scrollDown(lines: delta) }
        overlay.refresh()
        return true
    }

    func syncReadPause() {
        let away = window == nil || isHiddenOrHasHiddenAncestor
        feeder?.setHidden(away)
        let want = Self.pausesHiddenReads && away
        guard want != readPaused else { return }
        readPaused = want
        pane?.setReadPaused(want)
    }
}

@MainActor
final class TermInput {
    static let shared = TermInput()
    private let views = NSHashTable<HubTerminalView>.weakObjects()
    private var monitor: Any?

    func track(_ v: HubTerminalView) {
        views.add(v)
        guard monitor == nil else { return }
        monitor = NSEvent.addLocalMonitorForEvents(matching: [.keyDown, .flagsChanged, .mouseMoved]) { [weak self] event in
            MainActor.assumeIsolated { self?.consume(event) ?? false } ? nil : event
        }
    }

    func untrack(_ v: HubTerminalView) {
        views.remove(v)
    }

    func consume(_ event: NSEvent) -> Bool {
        switch event.type {
        case .keyDown:
            guard let v = event.window?.firstResponder as? HubTerminalView else { return false }
            return v.handlePolicyKey(event)
        default:
            let cmd = event.modifierFlags.contains(.command)
            let point = event.window?.mouseLocationOutsideOfEventStream
            for v in views.allObjects where v.window != nil && v.window === event.window && !v.isHiddenOrHasHiddenAncestor {
                v.updateHover(window: point, command: cmd)
            }
            return false
        }
    }
}
