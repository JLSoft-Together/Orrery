import AppKit
import OrreryUI

struct WheelZoomSteps: Equatable {
    static let pointsPerStep: CGFloat = 60
    private(set) var rest: CGFloat = 0

    mutating func feed(_ delta: CGFloat, precise: Bool) -> CommandId? {
        guard delta != 0 else { return nil }
        let sum = precise ? rest + delta : (delta > 0 ? Self.pointsPerStep : -Self.pointsPerStep)
        guard abs(sum) >= Self.pointsPerStep else {
            rest = sum
            return nil
        }
        rest = 0
        return sum > 0 ? .zoomIn : .zoomOut
    }

    static func applies(_ flags: NSEvent.ModifierFlags) -> Bool {
        flags.contains(.control) && flags.isDisjoint(with: [.option, .command])
    }
}

@MainActor
final class WheelZoom {
    private var token: Any?
    private var steps = WheelZoomSteps()
    private var run: (CommandId) -> Void = { _ in }

    func install(_ run: @escaping (CommandId) -> Void) {
        self.run = run
        guard token == nil else { return }
        token = NSEvent.addLocalMonitorForEvents(matching: .scrollWheel) { [weak self] event in
            guard WheelZoomSteps.applies(event.modifierFlags) else { return event }
            let delta = event.scrollingDeltaY
            let precise = event.hasPreciseScrollingDeltas
            let coasting = !event.momentumPhase.isEmpty
            MainActor.assumeIsolated {
                if !coasting { self?.feed(delta, precise: precise) }
            }
            return nil
        }
    }

    private func feed(_ delta: CGFloat, precise: Bool) {
        if let command = steps.feed(delta, precise: precise) { run(command) }
    }
}
