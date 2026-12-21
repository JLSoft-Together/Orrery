import CoreGraphics
import Foundation
import Observation

public struct TabSpringFrame: Equatable, Sendable {
    public var group: String
    public var rect: CGRect

    public init(group: String, rect: CGRect) {
        self.group = group
        self.rect = rect
    }
}

public enum TabSpring {
    public static let holdMs = 600

    public static func target(at point: CGPoint, frames: [String: TabSpringFrame], excluding group: String?) -> String? {
        for key in frames.keys.sorted() {
            guard let f = frames[key], f.group != group, f.rect.contains(point) else { continue }
            return key
        }
        return nil
    }
}

public struct TabSpringTracker: Equatable, Sendable {
    public private(set) var hovered: String?
    public private(set) var fired: String?

    public init() {}

    public mutating func move(to id: String?) -> Bool {
        guard id != hovered else { return false }
        hovered = id
        fired = nil
        return true
    }

    public mutating func fire() -> String? {
        guard let id = hovered, fired != id else { return nil }
        fired = id
        return id
    }

    public mutating func reset() {
        hovered = nil
        fired = nil
    }
}

@MainActor
final class TabFrameBook {
    private(set) var frames: [String: TabSpringFrame] = [:]

    func set(_ id: String, group: String, rect: CGRect?) {
        if let rect {
            let next = TabSpringFrame(group: group, rect: rect)
            if frames[id] != next { frames[id] = next }
        } else if frames[id]?.group == group {
            frames[id] = nil
        }
    }
}

@MainActor
@Observable
final class TabSpringDriver {
    private(set) var hovered: String?
    @ObservationIgnored var hold: Duration = .milliseconds(TabSpring.holdMs)
    @ObservationIgnored var onSpring: (String) -> Void = { _ in }
    @ObservationIgnored private var tracker = TabSpringTracker()
    @ObservationIgnored private var task: Task<Void, Never>?

    func hover(_ id: String?) {
        guard tracker.move(to: id) else { return }
        task?.cancel()
        task = nil
        hovered = id
        guard id != nil else { return }
        task = Task { [weak self, hold] in
            try? await Task.sleep(for: hold)
            guard !Task.isCancelled, let self else { return }
            if let fired = self.tracker.fire() { self.onSpring(fired) }
        }
    }

    func cancel() {
        task?.cancel()
        task = nil
        tracker.reset()
        if hovered != nil { hovered = nil }
    }
}
