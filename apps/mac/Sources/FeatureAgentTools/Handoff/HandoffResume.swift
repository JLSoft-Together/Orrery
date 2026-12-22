import Foundation
import OrreryBridge
import OrreryUI

public enum HandoffResume {
    public static func line(_ name: String) -> String? {
        guard InputRules.full(name, #"^HANDOFF[A-Za-z0-9._-]{0,180}\.md$"#), !name.contains("..") else { return nil }
        return L.f("m13.handoff.resumeLine", ".planning/\(name)")
    }
}

@MainActor
public final class HandoffFill {
    public struct Ports {
        public var sessions: () -> [TerminalSession]
        public var owner: (Int) async -> String?
        public var paneId: () -> String?
        public var open: () -> Bool
        public var paste: (String) -> Bool
        public var gaveUp: (String) -> Void

        public init(
            sessions: @escaping () -> [TerminalSession], owner: @escaping (Int) async -> String?, paneId: @escaping () -> String?,
            open: @escaping () -> Bool, paste: @escaping (String) -> Bool, gaveUp: @escaping (String) -> Void
        ) {
            self.sessions = sessions
            self.owner = owner
            self.paneId = paneId
            self.open = open
            self.paste = paste
            self.gaveUp = gaveUp
        }
    }

    public static let interval: Duration = .seconds(1)
    public static let attempts = 90

    private let line: String
    private let ports: Ports
    private var task: Task<Void, Never>?

    public init(line: String, ports: Ports) {
        self.line = line
        self.ports = ports
    }

    public func start(interval: Duration = HandoffFill.interval, attempts: Int = HandoffFill.attempts) {
        task?.cancel()
        task = Task { [weak self] in
            for _ in 0..<attempts {
                try? await Task.sleep(for: interval)
                guard !Task.isCancelled, let self, self.ports.open() else { return }
                if await self.fillIfReady() { return }
            }
            guard !Task.isCancelled, let self, self.ports.open() else { return }
            self.ports.gaveUp(self.line)
        }
    }

    public func cancel() {
        task?.cancel()
        task = nil
    }

    private func fillIfReady() async -> Bool {
        for s in ports.sessions() where s.provider == .claude && s.status == .idle && s.endedAt == nil {
            guard let pid = s.processId, let owner = await ports.owner(pid) else { continue }
            guard !Task.isCancelled, ports.open(), owner == ports.paneId() else { continue }
            return ports.paste(line)
        }
        return false
    }
}
