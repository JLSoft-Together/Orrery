import SwiftUI
import OrreryUI

struct TitleBarView: View {
    let title: String
    let chrome: TitleChrome
    let commands: () -> Void
    let jump: () -> Void

    var body: some View {
        ZStack {
            WindowDragArea()
            KitText(title, .smallStrong, tone: .secondary, truncation: .middle)
                .padding(.horizontal, Size.rail)
                .allowsHitTesting(false)
            HStack(spacing: Space.xs) {
                Spacer(minLength: chrome.leading)
                TitleHint(CommandId.palette.shortcut ?? Shortcut("k", .command), label: L.s("title.commands"), action: commands)
                TitleHint(CommandId.jump.shortcut ?? Shortcut("p", .command), label: L.s("title.jump"), action: jump)
            }
            .padding(.trailing, Space.md)
        }
        .frame(maxWidth: .infinity)
        .frame(height: chrome.height)
        .kitSurface(.chrome)
        .accessibilityElement(children: .contain)
        .accessibilityAddTraits(.isHeader)
    }
}
