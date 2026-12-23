import Foundation

public final class NoticeQueue: @unchecked Sendable {
    private let deliver: @Sendable (CoreNotice) async -> Void
    private let remove: @Sendable (String) async -> Void
    private let lock = NSLock()
    private var tail: Task<Void, Never>?

    public init(deliver: @escaping @Sendable (CoreNotice) async -> Void, remove: @escaping @Sendable (String) async -> Void) {
        self.deliver = deliver
        self.remove = remove
    }

    public func post(_ notice: CoreNotice) {
        append { [deliver] in await deliver(notice) }
    }

    public func withdraw(tag: String) {
        append { [remove] in await remove(tag) }
    }

    public func flush() async {
        await last()?.value
    }

    private func append(_ step: @escaping @Sendable () async -> Void) {
        lock.lock()
        defer { lock.unlock() }
        let previous = tail
        tail = Task {
            await previous?.value
            await step()
        }
    }

    private func last() -> Task<Void, Never>? {
        lock.lock()
        defer { lock.unlock() }
        return tail
    }
}
