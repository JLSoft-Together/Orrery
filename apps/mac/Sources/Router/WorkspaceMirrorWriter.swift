import Foundation

@MainActor
final class WorkspaceMirrorWriter {
    static let delayMs: UInt64 = 400

    private var last = ""
    private var latest = ""
    private var pending: Task<Void, Never>?
    private var writing: Task<Void, Never>?
    private let delayMs: UInt64
    var write: (String) async -> Bool = { _ in false }

    init(delayMs: UInt64 = WorkspaceMirrorWriter.delayMs) {
        self.delayMs = delayMs
    }

    func submit(_ json: String) {
        if json == latest, pending != nil { return }
        latest = json
        pending?.cancel()
        pending = nil
        guard json != last || writing != nil else { return }
        let wait = delayMs
        pending = Task { [weak self] in
            try? await Task.sleep(nanoseconds: wait * 1_000_000)
            guard !Task.isCancelled else { return }
            await self?.fire()
        }
    }

    private func fire() async {
        pending = nil
        await flush()
    }

    func flush() async {
        while let running = writing { await running.value }
        let json = latest
        guard json != last, !json.isEmpty else { return }
        let task = Task { [weak self] in
            guard let self else { return }
            if await self.write(json) { self.last = json }
            self.writing = nil
        }
        writing = task
        await task.value
    }
}
