import AppKit
import SwiftTerm

extension HubTerminalView: TermScanPane {
    var scanCwd: String? { cwd ?? requestedCwd }

    var scanCursorRow: Int? { terminalContentSnapshot(region: .rows(0..<0))?.cursorRow }

    var scanSignals: TermScanSignals {
        TermScanSignals(submits: submits, submitRow: submitRow, running: marks.running, newest: marks.commands.last?.id)
    }

    func scanLines(_ cursor: inout TermScanCursor) -> [String] {
        guard let head = terminalContentSnapshot(region: .rows(0..<0)), head.bufferKind == .normal else { return [] }
        let range = cursor.range(liveTop: head.liveTopRow, rows: head.dimensions.rows)
        guard !range.isEmpty, let snap = terminalContentSnapshot(region: .rows(range)) else { return [] }
        let rows = snap.rows.map { TermScanRow(abs: $0.absoluteRow, wrapped: $0.isWrapped, text: $0.text) }
        return cursor.lines(rows, liveTop: snap.liveTopRow, cursorRow: snap.cursorRow, cursorColumn: snap.cursorColumn)
    }
}
