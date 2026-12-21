import SwiftUI
import OrreryBridge
import OrreryUI

public enum UsageLoadState: Sendable, Equatable {
    case loading, failed, empty, ready

    public static let timeoutSeconds = 15

    public static func of(hasUsage: Bool, connection: ConnectionState, timedOut: Bool = false) -> UsageLoadState {
        if hasUsage { return .ready }
        switch connection {
        case .connecting: return .loading
        case .offline: return .failed
        case .live: return timedOut ? .failed : .loading
        case .fixture: return .empty
        }
    }
}

struct UsageSkeleton: View {
    var body: some View {
        VStack(alignment: .leading, spacing: Space.xl) {
            VStack(alignment: .leading, spacing: Space.md) {
                Shimmer(width: Size.statColumn, height: Space.lg)
                Shimmer(width: Size.statColumn * 2, height: Space.x4)
            }
            Card(spacing: Space.md) {
                Shimmer(width: Size.statColumn * 2, height: Space.lg)
                HStack(alignment: .bottom, spacing: Space.md) {
                    ForEach(0..<UsageSkeleton.bars, id: \.self) { i in
                        Shimmer(width: Size.statColumn / 2, height: Size.row * (1 + CGFloat(i % 4)))
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            Card(spacing: Space.md) {
                Shimmer(width: Size.statColumn * 2, height: Space.lg)
                ForEach(0..<UsageSkeleton.rows, id: \.self) { i in
                    Shimmer(width: Size.statColumn * (3 + CGFloat(i % 3)), height: Space.lg)
                        .frame(height: Size.row, alignment: .leading)
                }
            }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(L.s("state.loading"))
        .kitID("skeleton", "usage")
    }

    static let bars = 14
    static let rows = 5
}

struct UsageFailed: View {
    let retry: (() -> Void)?

    var body: some View {
        Banner(.offline, title: L.s("usage.error.title"), tone: .status(.error), content: {
            KitText(L.s("usage.error.message"), .small, tone: .secondary, lines: 3)
        }, actions: {
            if let retry { KitButton(L.s("usage.error.retry"), icon: .refresh, id: "usage-retry", action: retry) }
        })
        .kitID("status", "usage-error")
    }
}
