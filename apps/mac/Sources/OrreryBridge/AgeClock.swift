import Foundation
import Observation

@MainActor
@Observable
public final class AgeClock {
    public static let interval: Duration = .seconds(10)

    public private(set) var now: Date
    @ObservationIgnored private var loop: Task<Void, Never>?
    @ObservationIgnored private var listeners: [(Date) -> Void] = []
    @ObservationIgnored public private(set) var ticks = 0

    public init(now: Date = Date()) {
        self.now = now
    }

    public var running: Bool { loop != nil }

    public func onTick(_ listener: @escaping (Date) -> Void) {
        listeners.append(listener)
    }

    public func start(interval: Duration = AgeClock.interval) {
        guard loop == nil else { return }
        loop = Task { [weak self] in
            while !Task.isCancelled {
                try? await Task.sleep(for: interval)
                if Task.isCancelled { return }
                self?.tick(Date())
            }
        }
    }

    public func stop() {
        loop?.cancel()
        loop = nil
    }

    public func tick(_ date: Date) {
        now = date
        ticks += 1
        for l in listeners { l(date) }
    }
}
