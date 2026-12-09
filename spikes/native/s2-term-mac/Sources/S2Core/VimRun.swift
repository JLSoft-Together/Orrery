import Foundation
import SwiftTerm

public final class VimRun: LocalProcessDelegate, TerminalDelegate, @unchecked Sendable {
    public var terminal: Terminal!
    public var process: LocalProcess!
    let lock = NSLock()
    public var replyBytes = 0
    public var replyCalls = 0
    public var firstDrawNs: UInt64 = 0
    public var startNs: UInt64 = 0
    public var exited = false

    public init(cols: Int = 100, rows: Int = 30) {
        terminal = Terminal(delegate: self, options: TerminalOptions(cols: cols, rows: rows))
        process = LocalProcess(delegate: self, dispatchQueue: DispatchQueue(label: "vim"))
    }

    public func start(_ exe: String, _ args: [String]) {
        startNs = nowNs()
        process.startProcess(executable: exe, args: args, environment: ["TERM=xterm-256color", "HOME=/tmp"])
    }

    public func screen() -> [String] {
        lock.lock(); defer { lock.unlock() }
        return screenText(terminal)
    }

    public func processTerminated(_ source: LocalProcess, exitCode: Int32?) { exited = true }
    public func dataReceived(slice: ArraySlice<UInt8>) {
        lock.lock()
        terminal.feed(buffer: slice)
        lock.unlock()
        if firstDrawNs == 0, screen().contains(where: { $0.hasPrefix("~") }) { firstDrawNs = nowNs() }
    }
    public func getWindowSize() -> winsize { winsize(ws_row: UInt16(terminal.rows), ws_col: UInt16(terminal.cols), ws_xpixel: 0, ws_ypixel: 0) }

    public func send(source: Terminal, data: ArraySlice<UInt8>) {
        replyBytes += data.count
        replyCalls += 1
        process.send(data: data)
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
