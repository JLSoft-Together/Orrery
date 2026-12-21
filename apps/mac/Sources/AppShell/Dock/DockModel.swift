import Foundation

struct DockModel: Equatable {
    static let maxLabel = 9

    static func label(_ count: Int) -> String? {
        if count <= 0 { return nil }
        return count > maxLabel ? "\(maxLabel)+" : String(count)
    }
}
