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
    private(set) var grid: (cols: Int, rows: Int)?
    var onReady: (@MainActor () -> Void)?
    var onMarks: (@MainActor () -> Void)?
    private var pane: (any HubPane)?
    private var pump: Task<Void, Never>?
    private(set) var feeder: PaneFeed?
    private var pending: [UInt8] = []

    public override init(frame: CGRect) {
        super.init(frame: frame)
        terminalDelegate = self
    }

    public required init?(coder: NSCoder) {
        super.init(coder: coder)
        terminalDelegate = self
    }

    var isLive: Bool { phase == .live && pane != nil }

    func start(hub: any TerminalHub, owner: @escaping @MainActor () async -> String?, plan: @escaping @MainActor (String?) -> HubOpen?) {
        guard pump == nil else { return }
        pump = Task { [weak self] in
            let found = await owner()
            guard let self, !Task.isCancelled, let what = plan(found) else { return }
            self.spawned = what.spawned
            let size = self.terminalDimensions
            let feeder = PaneFeed(view: self)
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
            for await ev in session.events {
                self.handle(ev)
            }
            if self.phase != .ended { self.end(nil) }
        }
    }

    func handle(_ ev: HubEvent) {
        switch ev {
        case .ready(let id, _, _, _):
            paneId = id
            phase = .live
            onReady?()
            let t = terminalDimensions
            pane?.resize(cols: t.cols, rows: t.rows)
            if !pending.isEmpty {
                pane?.input(pending)
                pending.removeAll()
            }
        case .data(let bytes):
            feed(byteArray: bytes[...])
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
            onMarks?()
        }
    }

    func adopt(cols: Int, rows: Int) {
        guard cols > 0, rows > 0 else { return }
        grid = (cols, rows)
    }

    func toggleBookmark(line: Int) -> HubBookmarkToggle? {
        pane?.toggleBookmark(line: line)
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
        feeder?.close()
        if let pane {
            if spawned { pane.kill() } else { pane.detach() }
        }
        pane = nil
        phase = .ended
    }

    public func send(source: TerminalView, data: ArraySlice<UInt8>) {
        guard phase != .ended else { return }
        guard let pane, phase == .live else {
            pending.append(contentsOf: data)
            return
        }
        pane.input(Array(data))
    }

    public func sizeChanged(source: TerminalView, newCols: Int, newRows: Int) {
        guard phase == .live else { return }
        pane?.resize(cols: newCols, rows: newRows)
    }

    public func setTerminalTitle(source: TerminalView, title: String) {}
    public func hostCurrentDirectoryUpdate(source: TerminalView, directory: String?) {}
    public func scrolled(source: TerminalView, position: Double) {}
    public func rangeChanged(source: TerminalView, startY: Int, endY: Int) {}
    public func iTermContent(source: TerminalView, content: ArraySlice<UInt8>) {}

    public func clipboardCopy(source: TerminalView, content: Data) {
        guard let str = String(bytes: content, encoding: .utf8) else { return }
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(str, forType: .string)
    }

    public func requestOpenLink(source: TerminalView, link: String, params: [String: String]) {
        guard let url = URL(string: link), let scheme = url.scheme?.lowercased(), scheme == "http" || scheme == "https" else { return }
        NSWorkspace.shared.open(url)
    }
}
