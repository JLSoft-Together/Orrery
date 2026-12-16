import SwiftUI
import Observation

public enum FeedbackPhase: Sendable, Equatable {
    case none, disableOnly, spinner, stepLabel

    public var disablesInput: Bool { self != .none }
    public var hasIndicator: Bool { self == .spinner || self == .stepLabel }
    public var keepsWidth: Bool { self != .none }
}

public enum Feedback {
    public static let noneBelowMs = 100
    public static let disableBelowMs = 1000
    public static let spinnerUntilMs = 3000
    public static let deferMs = 200

    public static func phase(_ elapsedMs: Int) -> FeedbackPhase {
        if elapsedMs < noneBelowMs { return .none }
        if elapsedMs < disableBelowMs { return .disableOnly }
        if elapsedMs <= spinnerUntilMs { return .spinner }
        return .stepLabel
    }

    public static func shown(_ elapsedMs: Int) -> FeedbackPhase {
        switch phase(elapsedMs) {
        case .spinner where elapsedMs < disableBelowMs + deferMs: .disableOnly
        case .stepLabel where elapsedMs < spinnerUntilMs + 1 + deferMs: .spinner
        case let p: p
        }
    }

    public static func nowMs() -> Int { Int(DispatchTime.now().uptimeNanoseconds / 1_000_000) }
}

public struct FeedbackPending: Sendable, Equatable {
    private var startedMs: Int?

    public init() {}

    public var isActive: Bool { startedMs != nil }

    public mutating func begin(_ nowMs: Int) {
        if startedMs == nil { startedMs = nowMs }
    }

    public mutating func end() { startedMs = nil }

    public func elapsedMs(_ nowMs: Int) -> Int { startedMs.map { max(0, nowMs - $0) } ?? 0 }

    public func phase(_ nowMs: Int) -> FeedbackPhase {
        isActive ? Feedback.phase(elapsedMs(nowMs)) : .none
    }

    public func shown(_ nowMs: Int) -> FeedbackPhase {
        isActive ? Feedback.shown(elapsedMs(nowMs)) : .none
    }

    public func nextChangeMs(_ nowMs: Int) -> Int? {
        guard let started = startedMs else { return nil }
        let elapsed = max(0, nowMs - started)
        let marks = [
            Feedback.noneBelowMs,
            Feedback.disableBelowMs,
            Feedback.disableBelowMs + Feedback.deferMs,
            Feedback.spinnerUntilMs + 1,
            Feedback.spinnerUntilMs + 1 + Feedback.deferMs,
        ]
        return marks.first { $0 > elapsed }.map { started + $0 }
    }
}

@MainActor
public enum KitTimer {
    @discardableResult
    public static func delayed(_ delay: Duration, _ action: @escaping @MainActor () -> Void) -> Task<Void, Never> {
        Task { @MainActor in
            try? await Task.sleep(for: delay)
            guard !Task.isCancelled else { return }
            action()
        }
    }

    @discardableResult
    public static func every(_ interval: @escaping @MainActor () -> Duration, _ tick: @escaping @MainActor () async -> Bool) -> Task<Void, Never> {
        Task { @MainActor in
            while !Task.isCancelled {
                try? await Task.sleep(for: interval())
                guard !Task.isCancelled else { return }
                if await tick() == false { return }
            }
        }
    }
}

@MainActor
@Observable
public final class FeedbackWait {
    public private(set) var shown: FeedbackPhase = .none
    @ObservationIgnored private var pending = FeedbackPending()
    @ObservationIgnored private var timer: Task<Void, Never>?
    @ObservationIgnored private let clock: @MainActor () -> Int

    public init(clock: @escaping @MainActor () -> Int = { Feedback.nowMs() }) {
        self.clock = clock
    }

    public var isBusy: Bool { pending.isActive }

    public func begin() {
        pending.begin(clock())
        refresh()
    }

    public func end() {
        pending.end()
        timer?.cancel()
        timer = nil
        shown = .none
    }

    public func run<T>(_ work: () async -> T) async -> T {
        begin()
        defer { end() }
        return await work()
    }

    private func refresh() {
        let now = clock()
        let next = pending.shown(now)
        if next != shown { shown = next }
        timer?.cancel()
        timer = nil
        guard let at = pending.nextChangeMs(now) else { return }
        timer = KitTimer.delayed(.milliseconds(max(1, at - now))) { [weak self] in self?.refresh() }
    }
}

struct FeedbackStatus: View {
    let phase: FeedbackPhase
    let step: String?

    var body: some View {
        HStack(spacing: Space.sm) {
            Spinner("feedback", size: .sm, tone: .secondary)
            if phase == .stepLabel, let step { KitText(step, .small, tone: .secondary).lineLimit(1) }
        }
        .kitID("feedback", "status")
    }
}
