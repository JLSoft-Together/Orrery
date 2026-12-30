import AppKit
import SwiftTerm
import OrreryBridge
import OrreryUI

@MainActor
public final class HubTerminalView: TerminalView, TerminalViewDelegate, KeyReserving {
    public enum Phase: Equatable {
        case starting, live, ended
    }

    public private(set) var phase: Phase = .starting
    private(set) var spawned = false
    private(set) var paneId: String?
    private(set) var marks = ShellMarks()
    let prompt = PromptTracker()
    private(set) var grid: (cols: Int, rows: Int)?
    private(set) var cwd: String?
    var requestedCwd: String?
    private(set) var submits = 0
    private(set) var submitRow = 0
    var onOutput: (@MainActor () -> Void)?
    var isShell = true
    private(set) var shellPid: Int?
    var hasAgent: (@MainActor (Int) -> Bool)?
    var parked = false
    var onReady: (@MainActor () -> Void)?
    var onMarks: (@MainActor () -> Void)?
    var onWake: (@MainActor () -> Void)?
    var onHistory: (@MainActor () -> Void)?
    var onCommands: (@MainActor ([HubHistoryEntry]) -> Void)?
    var onFinished: (@MainActor ([HubCommand]) -> Void)?
    var onNotice: (@MainActor (TermNotice) -> Void)?
    var onAgentPaste: (@MainActor () -> Void)?
    var onOpenFile: (@MainActor (String, Int?, Int?) -> Void)?
    let overlay = TermOverlayView()
    var hover: TermLinkHit?
    var hoverKey: [Int] = []
    var swallowMouseUp = false
    var swallowRightUp = false
    var linkCursor = false
    var readPaused = false
    nonisolated(unsafe) static var pausesHiddenReads = false
    private(set) var pane: (any HubPane)?
    private var pump: Task<Void, Never>?
    private(set) var feeder: PaneFeed?
    private var pending: [UInt8] = []

    public override init(frame: CGRect) {
        super.init(frame: frame)
        configure()
    }

    public required init?(coder: NSCoder) {
        super.init(coder: coder)
        configure()
    }

    private func configure() {
        terminalDelegate = self
        linkReporting = .none
        enableOsc8Hyperlinks = false
        copyOnSelect = .off
        allowMouseReporting = true
        backspaceSendsControlH = false
        overlay.term = self
        overlay.frame = bounds
        overlay.autoresizingMask = [.width, .height]
        addSubview(overlay)
        TermInput.shared.track(self)
    }

    var isLive: Bool { phase == .live && pane != nil }

    func start(hub: any TerminalHub, owner: @escaping @MainActor () async -> String?, plan: @escaping @MainActor (String?) -> HubOpen?) {
        guard pump == nil else { return }
        pump = Task { [weak self] in
            let found = await owner()
            guard let self, !Task.isCancelled, let what = plan(found) else { return }
            self.spawned = what.spawned
            self.isShell = what.isShell
            let size = self.terminalDimensions
            let feeder = PaneFeed(view: self, prompt: self.prompt) { [weak self] in self?.onOutput?() }
            self.feeder = feeder
            guard let session = await hub.openHot(what, cols: size.cols, rows: size.rows, paneId: feeder.open()) else {
                feeder.close()
                self.end(L.s("terminal.unavailable"))
                return
            }
            guard !Task.isCancelled else {
                feeder.close()
                if what.spawned { session.pane.kill() } else { session.pane.detach() }
                return
            }
            self.pane = session.pane
            self.syncReadPause()
            for await ev in session.events {
                self.handle(ev)
            }
            if self.phase != .ended { self.end(nil) }
        }
    }

    func handle(_ ev: HubEvent) {
        switch ev {
        case .ready(let id, let pid, let dir, _):
            paneId = id
            shellPid = pid
            if !dir.isEmpty { cwd = dir }
            phase = .live
            onReady?()
            let t = terminalDimensions
            if t.cols >= 2, t.rows >= 1 { pane?.resize(cols: t.cols, rows: t.rows) }
            if !pending.isEmpty {
                pane?.input(pending)
                pending.removeAll()
            }
        case .data(let bytes):
            prompt.feed(bytes[...])
            feed(byteArray: bytes[...])
            onOutput?()
        case .exit:
            end(nil)
        case .gone, .closed:
            end(nil)
        case .error(let message):
            feed(text: "\r\n[\(message)]\r\n")
        case .resized(let cols, let rows):
            adopt(cols: cols, rows: rows)
        case .marks(let delta):
            marks.apply(delta)
            overlay.gutter = TermGutter.marks(marks)
            onMarks?()
            if !delta.history.isEmpty { onCommands?(delta.history) }
            if !delta.finished.isEmpty { onFinished?(delta.finished) }
        }
    }

    func adopt(cols: Int, rows: Int) {
        guard cols > 0, rows > 0 else { return }
        grid = (cols, rows)
    }

    @discardableResult
    func toggleBookmark(line: Int) -> HubBookmarkToggle? {
        guard let r = pane?.toggleBookmark(line: line) else { return nil }
        onNotice?(TermNotice.of(r))
        return r
    }

    private func end(_ note: String?) {
        guard phase != .ended else { return }
        phase = .ended
        pane = nil
        if let note { feed(text: "\r\n[\(note)]\r\n") }
    }

    func close() {
        pump?.cancel()
        pump = nil
        TermInput.shared.untrack(self)
        feeder?.close()
        if let pane {
            if spawned { pane.kill() } else { pane.detach() }
        }
        pane = nil
        phase = .ended
    }

    public func send(source: TerminalView, data: ArraySlice<UInt8>) {
        guard phase != .ended else { return }
        if data.contains(13), let row = scanCursorRow {
            submits += 1
            submitRow = row
        }
        guard let pane, phase == .live else {
            pending.append(contentsOf: data)
            return
        }
        pane.input(Array(data))
    }

    public func sizeChanged(source: TerminalView, newCols: Int, newRows: Int) {
        overlay.refresh()
        guard phase == .live, newCols >= 2, newRows >= 1 else { return }
        pane?.resize(cols: newCols, rows: newRows)
    }

    public func setTerminalTitle(source: TerminalView, title: String) {}
    public func hostCurrentDirectoryUpdate(source: TerminalView, directory: String?) {}
    public func scrolled(source: TerminalView, position: Double) { overlay.refresh() }
    public func rangeChanged(source: TerminalView, startY: Int, endY: Int) { overlay.refresh() }
    public func iTermContent(source: TerminalView, content: ArraySlice<UInt8>) {}

    public func clipboardCopy(source: TerminalView, content: Data) {
        guard let str = String(bytes: content, encoding: .utf8), !str.isEmpty, window?.firstResponder === self else { return }
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(str, forType: .string)
    }

    public func requestOpenLink(source: TerminalView, link: String, params: [String: String]) {
        TermLinkOpen.open(.url(link), file: onOpenFile)
    }

    public override func copy(_ sender: Any) {
        guard let text = copyText() else { return }
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(text, forType: .string)
    }

    public override func paste(_ sender: Any) {
        if !pasteSpecial(NSPasteboard.general) { super.paste(sender) }
    }

    public override func rightMouseDown(with event: NSEvent) {
        window?.makeFirstResponder(self)
        if copyLink(window: event.locationInWindow, to: NSPasteboard.general) {
            swallowRightUp = true
            return
        }
        super.rightMouseDown(with: event)
    }

    public override func rightMouseUp(with event: NSEvent) {
        if swallowRightUp {
            swallowRightUp = false
            return
        }
        super.rightMouseUp(with: event)
    }

    public override func mouseDown(with event: NSEvent) {
        if event.modifierFlags.contains(.command), let hit = linkHit(window: event.locationInWindow) {
            swallowMouseUp = true
            TermLinkOpen.open(hit.link.target, file: onOpenFile)
            return
        }
        super.mouseDown(with: event)
    }

    public override func mouseUp(with event: NSEvent) {
        if swallowMouseUp {
            swallowMouseUp = false
            return
        }
        super.mouseUp(with: event)
    }

    public override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        syncReadPause()
    }

    public override func viewDidHide() {
        super.viewDidHide()
        syncReadPause()
    }

    public override func viewDidUnhide() {
        super.viewDidUnhide()
        syncReadPause()
    }
}
