import Foundation
import os
import OrreryCoreFFI

public final class HotBytes: Sendable {
    public typealias Handler = @Sendable (UnsafeBufferPointer<UInt8>) -> Void

    public static let shared = HotBytes()

    private struct State {
        var handlers: [UInt64: Handler] = [:]
        var next: UInt64 = 0
        var installed = false
    }

    private let state = OSAllocatedUnfairLock(initialState: State())

    public init() {}

    public func register(_ handler: @escaping Handler) -> UInt64 {
        let (id, needsInstall) = state.withLock { s -> (UInt64, Bool) in
            s.next += 1
            s.handlers[s.next] = handler
            let first = !s.installed
            s.installed = true
            return (s.next, first)
        }
        if needsInstall { Self.install() }
        return id
    }

    public func unregister(_ id: UInt64) {
        state.withLock { _ = $0.handlers.removeValue(forKey: id) }
    }

    public var count: Int { state.withLock { $0.handlers.count } }

    @discardableResult
    func deliver(_ id: UInt64, _ bytes: UnsafeBufferPointer<UInt8>) -> Bool {
        guard let handler = state.withLock({ $0.handlers[id] }) else { return false }
        handler(bytes)
        return true
    }

    public func shutdown() {
        let was = state.withLock { s -> Bool in
            s.handlers.removeAll()
            let was = s.installed
            s.installed = false
            return was
        }
        if was { orrery_term_clear_byte_cb() }
    }

    private static func install() {
        orrery_term_set_byte_cb(nil) { _, pane, ptr, len in
            guard let ptr, len > 0 else { return }
            HotBytes.shared.deliver(pane, UnsafeBufferPointer(start: ptr, count: len))
        }
    }
}
