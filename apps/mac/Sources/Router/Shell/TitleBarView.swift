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
            HStack(spacing: Space.xs) {
                Spacer(minLength: chrome.leading)
                KitText(title, .smallStrong, tone: .secondary, truncation: .middle)
                    .frame(maxWidth: .infinity)
                    .padding(.horizontal, Space.md)
                    .layoutPriority(-1)
                    .allowsHitTesting(false)
                    .accessibilityElement(children: .combine)
                    .accessibilityAddTraits(.isHeader)
                TitleHint(CommandId.palette.shortcut ?? Shortcut("k", .command), label: L.s("title.commands"), action: commands)
                    .layoutPriority(1)
                TitleHint(CommandId.jump.shortcut ?? Shortcut("p", .command), label: L.s("title.jump"), action: jump)
                    .layoutPriority(1)
            }
            .padding(.trailing, Space.md)
        }
        .frame(maxWidth: .infinity)
        .frame(height: chrome.height)
        .kitSurface(.chrome)
        .accessibilityElement(children: .contain)
    }
}
