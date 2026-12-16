import SwiftUI
import OrreryBridge
import OrreryUI

struct PaletteMini: View {
    let tokens: TokensDto
    let stars: Bool

    var body: some View {
        GeometryReader { geo in
            let w = geo.size.width, h = geo.size.height
            ZStack(alignment: .topLeading) {
                Rectangle().fill(tokens.canvasColor)
                Rectangle().fill(tokens.sideColor).frame(width: w * 0.26, height: h)
                VStack(alignment: .leading, spacing: Space.xs) {
                    Capsule().fill(tokens.accentColor).frame(width: w * 0.3, height: Size.paletteMiniBar)
                    Capsule().fill(tokens.inkColor).frame(width: w * 0.5, height: Size.paletteMiniLine)
                    Capsule().fill(tokens.inkMutedColor).frame(width: w * 0.38, height: Size.paletteMiniLine)
                }
                .padding(Space.md)
                .frame(width: w * 0.62, alignment: .leading)
                .background(KitShape.inner.fill(tokens.surfaceColor))
                .offset(x: w * 0.32, y: h * 0.2)
                if stars {
                    ForEach(0..<5, id: \.self) { i in
                        Circle().fill(tokens.inkColor.opacity(0.7)).frame(width: Size.paletteMiniStar, height: Size.paletteMiniStar)
                            .offset(x: w * (0.34 + 0.13 * Double(i)), y: h * (0.08 + 0.05 * Double(i % 2)))
                    }
                }
            }
        }
        .frame(height: Size.paletteMini)
        .clipShape(KitShape.tag)
        .overlay(KitShape.tag.strokeBorder(tokens.lineColor, lineWidth: Size.seam))
        .accessibilityHidden(true)
    }
}
