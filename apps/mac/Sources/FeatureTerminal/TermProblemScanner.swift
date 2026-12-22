import Foundation
import OrreryBridge

struct TermScanSignals: Equatable {
    var submits = 0
    var submitRow = 0
    var running: UInt64?
    var newest: UInt64?
}

@MainActor
protocol TermScanPane: AnyObject {
    var scanCwd: String? { get }
    var scanSignals: TermScanSignals { get }
    var scanCursorRow: Int? { get }
    func scanLines(_ cursor: inout TermScanCursor) -> [String]
}

@MainActor
public final class TermProblemScanner {
    public static let maxProblems = 1000

    private struct Pane {
        weak var view: (any TermScanPane)?
        var cursor = TermScanCursor()
        var signals: TermScanSignals
        var epoch = 0
        var found: [TerminalProblem] = []
    }

    public var roots: () -> [String] = { [] }
    public var publish: ([TerminalProblem]) -> Void = { _ in }
    var parse: @Sendable ([String], String) -> [TerminalProblem] = { TerminalProblems.scan($0, cwd: $1) }
    private var panes: [String: Pane] = [:]
    private var dirty: Set<String> = []
    private var task: Task<Void, Never>?
    private var lastRoots: [String] = []
    private(set) var scans = 0

    public init() {}

    func output(_ id: String, view: any TermScanPane) {
        let signals = view.scanSignals
        guard var pane = panes[id], pane.view === view else {
            panes[id] = Pane(view: view, signals: signals)
            mark(id)
            return
        }
        var cleared = false
        if signals.submits != pane.signals.submits {
            cleared = expire(&pane, signals.submitRow) || cleared
        }
        let started = signals.running != nil && pane.signals.running == nil
        let quick = signals.running == nil && pane.signals.running == nil && signals.newest != pane.signals.newest
        if started || quick {
            cleared = expire(&pane, pane.cursor.end) || cleared
        }
        pane.signals = signals
        panes[id] = pane
        if cleared { emit() }
        mark(id)
    }

    func close(_ id: String) {
        dirty.remove(id)
        if panes.removeValue(forKey: id)?.found.isEmpty == false { emit() }
    }

    public func rootsChanged() {
        let next = roots().sorted()
        guard next != lastRoots else { return }
        lastRoots = next
        for id in panes.keys { mark(id) }
    }

    public func dismiss(under root: String) {
        var cleared = false
        for (id, var pane) in panes {
            let inside = pane.view?.scanCwd.map { Self.within($0, root) } == true || pane.found.contains { Self.within($0.file, root) }
            guard inside else { continue }
            cleared = expire(&pane, pane.view?.scanCursorRow ?? pane.cursor.end) || cleared
            panes[id] = pane
        }
        if cleared { emit() }
    }

    public func finish() async {
        while let task { await task.value }
    }

    static func within(_ path: String, _ root: String) -> Bool {
        let base = root.hasSuffix("/") ? String(root.dropLast()) : root
        return !base.isEmpty && (path == base || path.hasPrefix(base + "/"))
    }

    private func expire(_ pane: inout Pane, _ row: Int) -> Bool {
        pane.cursor.expire(row)
        pane.epoch += 1
        let had = !pane.found.isEmpty
        pane.found = []
        return had
    }

    private func wanted(_ id: String) -> Bool {
        guard let cwd = panes[id]?.view?.scanCwd else { return false }
        return roots().contains { Self.within(cwd, $0) }
    }

    private func mark(_ id: String) {
        guard wanted(id) else { return }
        dirty.insert(id)
        guard task == nil else { return }
        task = Task { [weak self] in await self?.run() }
    }

    private func run() async {
        while let id = dirty.popFirst() {
            guard var pane = panes[id], let view = pane.view, let cwd = view.scanCwd else { continue }
            let lines = view.scanLines(&pane.cursor)
            let epoch = pane.epoch
            panes[id] = pane
            guard !lines.isEmpty else { continue }
            scans += 1
            let parse = parse
            let found = await Task.detached(priority: .utility) { parse(lines, cwd) }.value
            guard var now = panes[id] else { continue }
            guard now.epoch == epoch else {
                dirty.insert(id)
                continue
            }
            var changed = false
            for p in found where !now.found.contains(p) {
                now.found.append(p)
                changed = true
            }
            if now.found.count > Self.maxProblems { now.found.removeFirst(now.found.count - Self.maxProblems) }
            panes[id] = now
            if changed { emit() }
        }
        task = nil
    }

    private func emit() {
        publish(panes.keys.sorted().flatMap { panes[$0]?.found ?? [] })
    }
}
