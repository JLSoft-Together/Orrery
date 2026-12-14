import Foundation
import Synchronization
import COrrery

public final class PaneFeed: @unchecked Sendable {
    var chunks: [[UInt8]] = []
    var queued = 0
    public init() {}
}

public final class PaneHub: Sendable {
    private let feeds = Mutex<[UInt64: PaneFeed]>([:])
    public let onData: (@Sendable (UInt64) -> Void)?

    public init(onData: (@Sendable (UInt64) -> Void)? = nil) { self.onData = onData }

    public func push(_ pane: UInt64, _ ptr: UnsafePointer<UInt8>, _ len: Int) {
        let chunk = [UInt8](UnsafeBufferPointer(start: ptr, count: len))
        let first = feeds.withLock { d -> Bool in
            let f = d[pane] ?? PaneFeed()
            d[pane] = f
            let wasEmpty = f.chunks.isEmpty
            f.chunks.append(chunk)
            f.queued += len
            return wasEmpty
        }
        if first { onData?(pane) }
    }

    public func take(_ pane: UInt64, max: Int) -> [UInt8] {
        feeds.withLock { d -> [UInt8] in
            guard let f = d[pane], !f.chunks.isEmpty else { return [] }
            var out: [UInt8] = []
            out.reserveCapacity(Swift.min(max, f.queued))
            while !f.chunks.isEmpty && out.count < max {
                let c = f.chunks[0]
                if out.count + c.count <= max || out.isEmpty {
                    out.append(contentsOf: c)
                    f.chunks.removeFirst()
                } else {
                    let room = max - out.count
                    out.append(contentsOf: c[0..<room])
                    f.chunks[0] = Array(c[room...])
                }
            }
            f.queued -= out.count
            return out
        }
    }

    public func queued(_ pane: UInt64) -> Int { feeds.withLock { $0[pane]?.queued ?? 0 } }

    public func install() {
        orrery_term_set_byte_cb(Unmanaged.passRetained(self).toOpaque()) { ctx, pane, ptr, len in
            guard let ctx, let ptr else { return }
            Unmanaged<PaneHub>.fromOpaque(ctx).takeUnretainedValue().push(pane, ptr, len)
        }
    }

    public func uninstall() { orrery_term_clear_byte_cb() }
}
