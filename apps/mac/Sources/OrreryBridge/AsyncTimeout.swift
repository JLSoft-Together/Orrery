import Foundation

public func raceTimeout<T: Sendable>(_ limit: Duration, fallback: T, _ op: @escaping @Sendable () async -> T) async -> T {
    let gate = TimeoutGate<T>()
    return await withCheckedContinuation { cont in
        gate.install(cont)
        let work = Task.detached {
            let value = await op()
            gate.finish(value)
        }
        let timer = Task.detached {
            try? await Task.sleep(for: limit)
            gate.finish(fallback)
            work.cancel()
        }
        gate.onDone { timer.cancel() }
    }
}

private final class TimeoutGate<T: Sendable>: @unchecked Sendable {
    private let lock = NSLock()
    private var cont: CheckedContinuation<T, Never>?
    private var done = false
    private var cleanup: (@Sendable () -> Void)?

    func install(_ c: CheckedContinuation<T, Never>) {
        lock.withLock { cont = c }
    }

    func onDone(_ block: @escaping @Sendable () -> Void) {
        let run = lock.withLock { () -> Bool in
            if done { return true }
            cleanup = block
            return false
        }
        if run { block() }
    }

    func finish(_ value: T) {
        let (c, clean) = lock.withLock { () -> (CheckedContinuation<T, Never>?, (@Sendable () -> Void)?) in
            guard !done else { return (nil, nil) }
            done = true
            let pair = (cont, cleanup)
            cont = nil
            cleanup = nil
            return pair
        }
        c?.resume(returning: value)
        clean?()
    }
}
