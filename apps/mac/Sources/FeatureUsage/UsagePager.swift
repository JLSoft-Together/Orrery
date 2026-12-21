import SwiftUI
import OrreryUI

public struct UsagePage: Equatable, Sendable {
    public static let size = 15

    public let index: Int
    public let count: Int
    public let total: Int

    public init(index: Int, total: Int, size: Int = UsagePage.size) {
        let pages = max(1, (max(0, total) + size - 1) / size)
        self.count = pages
        self.total = max(0, total)
        self.index = min(max(0, index), pages - 1)
    }

    public static func index(keeping index: Int, old: [String], new: [String]) -> Int {
        old == new ? index : 0
    }

    public var hasPrev: Bool { index > 0 }
    public var hasNext: Bool { index < count - 1 }
    public var isSingle: Bool { count <= 1 }

    public func range(size: Int = UsagePage.size) -> Range<Int> {
        let lo = min(index * size, total)
        return lo..<min(lo + size, total)
    }

    public func slice<T>(_ rows: [T], size: Int = UsagePage.size) -> [T] {
        Array(rows[range(size: size).clamped(to: 0..<rows.count)])
    }
}

struct UsagePager: View {
    let page: UsagePage
    let go: (Int) -> Void

    var body: some View {
        HStack(spacing: Space.sm) {
            Spacer(minLength: 0)
            IconButton(.chevronLeft, label: L.s("usage.page.prev"), id: "usage-page-prev") { go(page.index - 1) }
                .disabled(!page.hasPrev)
            KitText(L.f("usage.page.of", page.index + 1, page.count), .caption, tone: .secondary)
                .accessibilityLabel(L.f("usage.page.of", page.index + 1, page.count))
                .kitID("status", "usage-page")
            IconButton(.chevronRight, label: L.s("usage.page.next"), id: "usage-page-next") { go(page.index + 1) }
                .disabled(!page.hasNext)
        }
        .accessibilityElement(children: .contain)
        .kitID("toolbar", "usage-pager")
    }
}
