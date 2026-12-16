import SwiftUI
import OrreryUI

struct OrbitNoticeView: View {
    let notice: OrbitNotice

    var body: some View {
        HStack(spacing: Space.sm) {
            KitIcon(notice.error ? .error : .done, size: .sm, tone: .status(notice.error ? .error : .done))
            KitText(notice.text, .small, tone: notice.error ? .status(.error) : .primary)
        }
        .padding(.horizontal, Space.lg)
        .padding(.vertical, Space.sm)
        .kitSurface(.raised)
        .clipShape(KitShape.card)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.updatesFrequently)
        .kitID("board", "notice")
        .onAppear { A11yAnnounce.post(notice.text) }
        .onChange(of: notice) { _, next in A11yAnnounce.post(next.text) }
    }
}
