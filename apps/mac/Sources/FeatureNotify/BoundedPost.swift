import Foundation

enum BoundedPost {
    static func run(_ n: OutgoingNotification, via poster: any NotificationPoster, timeout: Duration) async {
        await withCheckedContinuation { (c: CheckedContinuation<Void, Never>) in
            let gate = Gate(c)
            Task {
                await poster.post(n)
                gate.fire()
            }
            Task {
                try? await Task.sleep(for: timeout)
                gate.fire()
            }
        }
    }

    private final class Gate: @unchecked Sendable {
        private let lock = NSLock()
        private var continuation: CheckedContinuation<Void, Never>?

        init(_ c: CheckedContinuation<Void, Never>) {
            continuation = c
        }

        func fire() {
            lock.lock()
            let c = continuation
            continuation = nil
            lock.unlock()
            c?.resume()
        }
    }
}
