import Foundation
import FeatureNotify

struct DockModel: Equatable {
    static let maxLabel = 9

    private var gate = AttentionGate()

    static func label(_ count: Int) -> String? {
        if count <= 0 { return nil }
        return count > maxLabel ? "\(maxLabel)+" : String(count)
    }

    mutating func update(waiting: Int, active: Bool) -> (label: String?, bounce: Bool) {
        (Self.label(waiting), gate.shouldBounce(waiting: waiting, active: active))
    }
}
