import Foundation

@MainActor
final class WorkspaceMirrorWriter {
    static let delayMs: UInt64 = 400

    private var last = ""
    private var latest = ""
    private var pending: Task<Void, Never>?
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
        guard json != last else { return }
        let wait = delayMs
        pending = Task { [weak self] in
            try? await Task.sleep(nanoseconds: wait * 1_000_000)
            guard !Task.isCancelled else { return }
            await self?.fire()
        }
    }

    private func fire() async {
        await flush()
        pending = nil
    }

    func flush() async {
        let json = latest
        guard json != last, !json.isEmpty else { return }
        if await write(json) { last = json }
    }
}
