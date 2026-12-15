import Foundation
import OrreryBridge

extension RailModel {
    static let peekDelay: Duration = .milliseconds(400)
    static let peekGrace: Duration = .milliseconds(120)

    public func rowHover(_ ref: SessionRef, y: CGFloat, inside: Bool) {
        hoverTask?.cancel()
        if inside {
            if peek?.ref == ref {
                peekY = y
                return
            }
            hoverTask = Task { [weak self] in
                try? await Task.sleep(for: Self.peekDelay)
                guard !Task.isCancelled else { return }
                self?.showPeek(ref, y: y)
            }
        } else {
            scheduleHide()
        }
    }

    public func cardHover(inside: Bool) {
        hoverTask?.cancel()
        if !inside { scheduleHide() }
    }

    public func hidePeek() {
        hoverTask?.cancel()
        if peek != nil { peek = nil }
    }

    func scheduleHide() {
        hoverTask = Task { [weak self] in
            try? await Task.sleep(for: Self.peekGrace)
            guard !Task.isCancelled else { return }
            self?.peek = nil
        }
    }

    func showPeek(_ ref: SessionRef, y: CGFloat) {
        guard let built = RailPeekBuilder.build(ref: ref, inputs: inputs, now: lastNow) else { return }
        peekY = y
        peek = built
    }

    func refreshPeek() {
        guard let ref = peek?.ref else { return }
        let next = RailPeekBuilder.build(ref: ref, inputs: inputs, now: lastNow)
        if next != peek { peek = next }
    }
}
