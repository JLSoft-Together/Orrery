import SwiftUI
import OrreryBridge
import OrreryUI

struct ShareBar: View {
    let app: AppModel

    var body: some View {
        if app.shell.share.on {
            Banner(.shareOn, title: L.s("share.bar.title"), tone: .status(.waiting)) {
                KitText(L.f("share.bar.hint", CommandId.shareMode.shortcut?.display ?? ""), .small, tone: .secondary)
            } actions: {
                KitButton(L.s("share.bar.off"), variant: .ghost) { app.toggleShare() }
            }
            .frame(maxWidth: Size.shareBar)
            .padding(.bottom, Size.statusBar + Space.lg)
            .accessibilityAddTraits(.updatesFrequently)
            .kitID("banner", "share")
        }
    }
}
