import Foundation
import OrreryBridge

public struct AgentTarget: Sendable, Equatable, Identifiable {
    public var id: String
    public var title: String
    public var target: PaneTarget

    public init(id: String, title: String, target: PaneTarget) {
        self.id = id
        self.title = title
        self.target = target
    }
}

public struct DeviceAgentPaste: Sendable {
    public var targets: @MainActor @Sendable () -> [AgentTarget]
    public var input: any PaneInput

    public init(targets: @escaping @MainActor @Sendable () -> [AgentTarget], input: any PaneInput) {
        self.targets = targets
        self.input = input
    }
}

enum ShotStore {
    static let folder = "orrery-device-shots"
    static let keepSeconds: TimeInterval = 86_400

    static func directory(_ base: URL = FileManager.default.temporaryDirectory) -> URL {
        base.appendingPathComponent(folder, isDirectory: true)
    }

    static func fileName(device: String, at date: Date) -> String {
        let f = DateFormatter()
        f.locale = Locale(identifier: "en_US_POSIX")
        f.dateFormat = "yyyyMMdd-HHmmss"
        let safe = device.map { $0.isASCII && ($0.isLetter || $0.isNumber) ? $0 : "-" }
        return "shot-\(f.string(from: date))-\(String(safe.prefix(24))).png"
    }

    static func write(_ data: Data, device: String, base: URL = FileManager.default.temporaryDirectory, now: Date = Date()) -> URL? {
        let dir = directory(base)
        let fm = FileManager.default
        do {
            try fm.createDirectory(at: dir, withIntermediateDirectories: true)
            prune(dir, now: now)
            let url = dir.appendingPathComponent(fileName(device: device, at: now))
            try data.write(to: url, options: .atomic)
            return url
        } catch {
            return nil
        }
    }

    static func prune(_ dir: URL, now: Date) {
        let fm = FileManager.default
        let items = (try? fm.contentsOfDirectory(at: dir, includingPropertiesForKeys: [.contentModificationDateKey])) ?? []
        for u in items where u.lastPathComponent.hasPrefix("shot-") {
            let m = (try? u.resourceValues(forKeys: [.contentModificationDateKey]))?.contentModificationDate ?? now
            if now.timeIntervalSince(m) > keepSeconds { try? fm.removeItem(at: u) }
        }
    }

    static func insertText(_ path: String) -> String { path + " " }
}
