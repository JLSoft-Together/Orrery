import Foundation
import OrreryBridge

public struct QueueItem: Sendable, Equatable, Codable, Identifiable {
    public var id: String
    public var text: String
}

public struct PaneQueue: Sendable, Equatable, Codable {
    public static let maxItems = 50
    public static let maxText = 20_000
    public var items: [QueueItem] = []
    public var paused = false

    public init(items: [QueueItem] = [], paused: Bool = false) {
        self.items = items
        self.paused = paused
    }

    static func clean(_ text: String) -> String {
        String(text.trimmingCharacters(in: .whitespacesAndNewlines).prefix(maxText))
    }

    @discardableResult
    public mutating func add(_ text: String, id: String = UUID().uuidString.lowercased()) -> Bool {
        let t = Self.clean(text)
        guard !t.isEmpty, items.count < Self.maxItems else { return false }
        items.append(QueueItem(id: id, text: t))
        return true
    }

    public func position(of text: String) -> Int? {
        let t = Self.clean(text)
        return items.firstIndex { $0.text == t }.map { $0 + 1 }
    }

    public mutating func remove(_ id: String) {
        items.removeAll { $0.id == id }
    }

    public mutating func move(_ id: String, by delta: Int) {
        guard let from = items.firstIndex(where: { $0.id == id }) else { return }
        let to = min(max(from + delta, 0), items.count - 1)
        guard to != from else { return }
        items.insert(items.remove(at: from), at: to)
    }

    public mutating func takeNext() -> QueueItem? {
        items.isEmpty ? nil : items.removeFirst()
    }

    public mutating func sanitize() {
        items = items.filter { !$0.text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }.prefix(Self.maxItems).map {
            QueueItem(id: $0.id, text: String($0.text.prefix(Self.maxText)))
        }
    }
}

public enum QueueAutoFill {
    public static func shouldFill(previous: SessionStatus?, next: SessionStatus, paused: Bool, hasItems: Bool) -> Bool {
        !paused && hasItems && previous == .working && next == .idle
    }
}
