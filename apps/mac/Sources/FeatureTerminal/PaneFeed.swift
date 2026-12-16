import AppKit
import os
import SwiftTerm
import OrreryBridge

final class PaneFeed: Sendable {
    nonisolated(unsafe) private weak var view: TerminalView?
    private let counters = OSAllocatedUnfairLock(initialState: (chunks: 0, bytes: 0))
    private let idBox = OSAllocatedUnfairLock<UInt64?>(initialState: nil)
    private let router: HotBytes

    init(view: TerminalView, router: HotBytes = .shared) {
        self.view = view
        self.router = router
    }

    var paneId: UInt64? { idBox.withLock { $0 } }
    var chunks: Int { counters.withLock { $0.chunks } }
    var bytes: Int { counters.withLock { $0.bytes } }

    func open() -> UInt64 {
        if let id = paneId { return id }
        let id = router.register { [self] buffer in push(buffer) }
        idBox.withLock { $0 = id }
        return id
    }

    func close() {
        guard let id = idBox.withLock({ let v = $0; $0 = nil; return v }) else { return }
        router.unregister(id)
    }

    func push(_ buffer: UnsafeBufferPointer<UInt8>) {
        guard let view, !buffer.isEmpty else { return }
        let n = buffer.count
        counters.withLock {
            $0.chunks += 1
            $0.bytes += n
        }
        view.feed(byteArray: Array(buffer)[...])
    }
}
