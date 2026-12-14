import Foundation
import SwiftTerm

public final class CountingDelegate: TerminalDelegate {
    public var sent: [UInt8] = []
    public var sendCalls = 0
    public init() {}
    public func send(source: Terminal, data: ArraySlice<UInt8>) {
        sent.append(contentsOf: data)
        sendCalls += 1
    }
    public func showCursor(source: Terminal) {}
    public func hideCursor(source: Terminal) {}
    public func setTerminalTitle(source: Terminal, title: String) {}
    public func setTerminalIconTitle(source: Terminal, title: String) {}
    public func sizeChanged(source: Terminal) {}
    public func bufferActivated(source: Terminal) {}
    public func windowCommand(source: Terminal, command: Terminal.WindowManipulationCommand) -> [UInt8]? { nil }
    public func scrolled(source: Terminal, yDisp: Int) {}
    public func linefeed(source: Terminal) {}
    public func hostCurrentDirectoryUpdated(source: Terminal) {}
}

public func screenText(_ t: Terminal) -> [String] {
    (0..<t.rows).map { r in
        (t.getLine(row: r)?.translateToString(trimRight: true, skipNullCellsFollowingWide: true) ?? "").replacingOccurrences(of: "\u{0}", with: " ")
    }
}
