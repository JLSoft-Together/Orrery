import AppKit
import SwiftTerm
import COrrery
import S2Core
import os

enum FeedMode: String { case direct, hub, hubImmediate = "hub-imm" }

let signposter = OSSignposter(subsystem: "dev.ccm.s2", category: "term")

final class PaneCtl: NSObject {
    let id: UInt64
    let view: TerminalView
    let mode: FeedMode
    var link: CADisplayLink?
    var linkOn = false
    nonisolated(unsafe) var fedBytes = 0
    nonisolated(unsafe) var echoFedNs: UInt64 = 0
    nonisolated(unsafe) var echoRenders = 0

    @MainActor init(id: UInt64, frame: NSRect, mode: FeedMode, scrollback: Int) {
        self.id = id
        self.mode = mode
        view = TerminalView(frame: frame, options: TerminalOptions(cols: 80, rows: 24, scrollback: scrollback))
        super.init()
        view.terminalDelegate = self
        view.font = NSFont.monospacedSystemFont(ofSize: 12, weight: .regular)
        view.suspendsRenderingWhenNotVisible = true
    }

    func startLink() {
        guard link == nil else { return }
        link = view.displayLink(target: self, selector: #selector(tick(_:)))
        link?.isPaused = true
        link?.add(to: .main, forMode: .common)
    }

    func ingest(_ ptr: UnsafePointer<UInt8>, _ len: Int) {
        switch mode {
        case .direct:
            let bytes = [UInt8](UnsafeBufferPointer(start: ptr, count: len))
            view.feed(byteArray: bytes[...])
            fedBytes += len
            if len < 64 { markEchoFed() }
        case .hub, .hubImmediate:
            Self.hub.push(id, ptr, len)
        }
    }

    nonisolated(unsafe) static var hub = PaneHub()

    func markEchoFed() {
        echoRenders = view.diagnostics.renders
        echoFedNs = nowNs()
    }

    func wake() {
        if mode == .hubImmediate {
            DispatchQueue.main.async { [self] in drain() }
        } else {
            DispatchQueue.main.async { [self] in
                if link == nil { startLink() }
                link?.isPaused = false
            }
        }
    }

    @objc func tick(_ l: CADisplayLink) {
        let more = drain()
        if !more { l.isPaused = true }
    }

    @discardableResult
    func drain() -> Bool {
        let chunk = Self.hub.take(id, max: 512 * 1024)
        if chunk.isEmpty { return false }
        view.feed(byteArray: chunk[...])
        fedBytes += chunk.count
        if chunk.count < 64 { markEchoFed() }
        return Self.hub.queued(id) > 0
    }
}

extension PaneCtl: TerminalViewDelegate {
    @MainActor func rangeChanged(source: TerminalView, startY: Int, endY: Int) {}
    @MainActor func sizeChanged(source: TerminalView, newCols: Int, newRows: Int) {}
    @MainActor func setTerminalTitle(source: TerminalView, title: String) {}
    @MainActor func hostCurrentDirectoryUpdate(source: TerminalView, directory: String?) {}
    @MainActor func scrolled(source: TerminalView, position: Double) {}
    @MainActor func requestOpenLink(source: TerminalView, request: TerminalLinkRequest) {}
    @MainActor func requestOpenLink(source: TerminalView, link: String, params: [String: String]) {}
    @MainActor func bell(source: TerminalView) {}

    @MainActor func send(source: TerminalView, data: ArraySlice<UInt8>) {
        let bytes = Array(data)
        bytes.withUnsafeBufferPointer { orrery_term_write(id, $0.baseAddress, $0.count) }
    }
}
