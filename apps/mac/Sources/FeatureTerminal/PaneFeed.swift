import AppKit
import os
import SwiftTerm
import OrreryBridge

final class PaneFeed: Sendable {
    static let hiddenCap = 2 * 1024 * 1024
    static let hiddenFlush: TimeInterval = 1

    static let drainBlock = 256 * 1024
    static let tailMax = 32
    static let signalDelay: TimeInterval = 1

    private struct Hold {
        var hidden = false
        var bytes: [UInt8] = []
        var timer = false
        var tail: [UInt8] = []
    }

    nonisolated(unsafe) private weak var view: TerminalView?
    private let counters = OSAllocatedUnfairLock(initialState: (chunks: 0, bytes: 0))
    private let idBox = OSAllocatedUnfairLock<UInt64?>(initialState: nil)
    private let hold = OSAllocatedUnfairLock(initialState: Hold())
    private let order = NSLock()
    private let router: HotBytes
    private let prompt: PromptTracker?
    private let signal = OSAllocatedUnfairLock(initialState: false)
    private let onOutput: (@MainActor @Sendable () -> Void)?

    init(view: TerminalView, router: HotBytes = .shared, prompt: PromptTracker? = nil, onOutput: (@MainActor @Sendable () -> Void)? = nil) {
        self.onOutput = onOutput
        self.view = view
        self.router = router
        self.prompt = prompt
    }

    var paneId: UInt64? { idBox.withLock { $0 } }
    var chunks: Int { counters.withLock { $0.chunks } }
    var bytes: Int { counters.withLock { $0.bytes } }
    var held: Int { hold.withLock { $0.bytes.count } }
    var isHidden: Bool { hold.withLock { $0.hidden } }

    func open() -> UInt64 {
        if let id = paneId { return id }
        let id = router.register { [self] buffer in push(buffer) }
        idBox.withLock { $0 = id }
        return id
    }

    func close() {
        guard let id = idBox.withLock({ let v = $0; $0 = nil; return v }) else { return }
        router.unregister(id)
        hold.withLock {
            $0.bytes.removeAll()
            $0.tail = []
        }
    }

    func setHidden(_ hidden: Bool) {
        order.withLock {
            hold.withLock { h in
                h.hidden = hidden
                h.tail = []
            }
        }
        if !hidden { drainAll() }
    }

    func push(_ buffer: UnsafeBufferPointer<UInt8>) {
        guard view != nil, !buffer.isEmpty else { return }
        let n = buffer.count
        counters.withLock {
            $0.chunks += 1
            $0.bytes += n
        }
        let copy = Array(buffer)
        prompt?.feed(copy[...])
        let action = order.withLock { () -> (drain: Bool, arm: Bool) in
            let (hidden, empty, tail) = hold.withLock { ($0.hidden, $0.bytes.isEmpty, $0.tail) }
            if !hidden && empty {
                view?.feed(byteArray: copy[...])
                return (false, false)
            }
            let scanned = hidden ? Self.scan(tail: tail, chunk: copy) : (asks: false, tail: [UInt8]())
            let asks = scanned.asks
            let newTail = scanned.tail
            return hold.withLock { h in
                h.bytes.append(contentsOf: copy)
                guard h.hidden else { return (true, false) }
                h.tail = newTail
                if asks || h.bytes.count >= Self.hiddenCap { return (true, false) }
                if h.timer { return (false, false) }
                h.timer = true
                return (false, true)
            }
        }
        if action.drain {
            drainAll()
        } else if action.arm {
            DispatchQueue.main.asyncAfter(deadline: .now() + Self.hiddenFlush) { [self] in tick() }
        }
        announce()
    }

    private func announce() {
        guard let onOutput, signal.withLock({ armed in
            defer { armed = true }
            return !armed
        }) else { return }
        DispatchQueue.main.asyncAfter(deadline: .now() + Self.signalDelay) { [self] in
            signal.withLock { $0 = false }
            MainActor.assumeIsolated { onOutput() }
        }
    }

    private func tick() {
        hold.withLock { $0.timer = false }
        drainAll()
    }

    private func drainAll() {
        while true {
            let finished = order.withLock { () -> Bool in
                let block: [UInt8] = hold.withLock { h in
                    let n = min(h.bytes.count, Self.drainBlock)
                    if n == 0 { return [] }
                    let out = Array(h.bytes[0..<n])
                    h.bytes.removeFirst(n)
                    return out
                }
                if block.isEmpty { return true }
                view?.feed(byteArray: block[...])
                return false
            }
            if finished { break }
        }
    }

    static func scan(tail: [UInt8], chunk: [UInt8]) -> (asks: Bool, tail: [UInt8]) {
        let all = tail.isEmpty ? chunk : tail + chunk
        if asksTerminal(all) { return (true, []) }
        if let idx = all.lastIndex(of: 0x1b), all.count - idx <= tailMax {
            return (false, Array(all[idx...]))
        }
        return (false, [])
    }

    static func asksTerminal(_ b: UnsafeBufferPointer<UInt8>) -> Bool {
        asksTerminal(Array(b))
    }

    static func asksTerminal(_ b: [UInt8]) -> Bool {
        let n = b.count
        var i = 0
        while i + 1 < n {
            if b[i] == 0x1b {
                if b[i + 1] == 0x5b {
                    if csiAsks(b, i + 2) { return true }
                } else if b[i + 1] == 0x5d {
                    if oscAsks(b, i + 2) { return true }
                }
            }
            i += 1
        }
        return false
    }

    private static func csiAsks(_ b: [UInt8], _ start: Int) -> Bool {
        let n = b.count
        var j = start
        while j < n, (0x30...0x3f).contains(b[j]) { j += 1 }
        let paramEnd = j
        while j < n, (0x20...0x2f).contains(b[j]) { j += 1 }
        guard j < n else { return false }
        let final = b[j]
        let params = b[start..<paramEnd]
        let inter = b[paramEnd..<j]
        if inter.isEmpty {
            switch final {
            case 0x63, 0x6e, 0x74: return true
            case 0x71: return params.first == 0x3e
            case 0x75: return Array(params) == [0x3f]
            default: return false
            }
        }
        return Array(inter) == [0x24] && final == 0x70
    }

    private static func oscAsks(_ b: [UInt8], _ start: Int) -> Bool {
        guard start + 3 < b.count else { return false }
        return b[start] == 0x31
            && (b[start + 1] == 0x30 || b[start + 1] == 0x31)
            && b[start + 2] == 0x3b
            && b[start + 3] == 0x3f
    }
}
