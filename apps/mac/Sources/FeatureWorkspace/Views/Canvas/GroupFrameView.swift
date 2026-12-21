import SwiftUI
import OrreryBridge
import OrreryUI

enum GroupTone {
    static let count = 8

    static func rgba(_ index: Int?, _ p: Palette) -> RGBA {
        guard let index else { return p.line2 }
        let list = [p.accent, p.working, p.waiting, p.done, p.error, p.agentClaude, p.agentCodex, p.idle]
        return list[abs(index) % list.count]
    }
}

struct GroupFrameView: View {
    @Environment(ThemeStore.self) private var theme
    @State private var editing = false
    @State private var draft = ""
    let frame: WsFrame
    let rect: CGRect
    let onChange: (String?, Int?) -> Void
    var onFold: () -> Void = {}

    var body: some View {
        let p = theme.palette
        let tone = GroupTone.rgba(frame.tone.map { Int($0) }, p)
        let title = frame.name ?? (frame.project as NSString).lastPathComponent
        RoundedRectangle(cornerRadius: Radius.control)
            .strokeBorder(tone.color, lineWidth: 1.5)
            .background(RoundedRectangle(cornerRadius: Radius.control).fill(tone.with(alpha: 0.06).color))
            .overlay(alignment: .topLeading) {
                if frame.folded && CanvasGeometry.isStrip(rect) {
                    verticalStrip(title: title, tone: tone)
                } else {
                    head(title: title, tone: tone)
                }
            }
            .frame(width: rect.width, height: rect.height)
            .offset(x: rect.minX, y: rect.minY)
            .kitID("ws", "frame-\(frame.project)")
    }

    private func verticalStrip(title: String, tone: RGBA) -> some View {
        let length = max(0, min(rect.height - 96, 180))
        return VStack(spacing: Space.md) {
            IconButton(.chevronRight, label: L.s("ws.frame.unfold"), size: .sm, id: "ws-frame-unfold-\(frame.project)", action: onFold)
            Circle().fill(tone.color).frame(width: Size.dot, height: Size.dot)
            KitText(L.f("ws.frame.count", frame.keys.count), .small, tone: .tertiary)
            KitText(title, .smallStrong, truncation: .tail)
                .fixedSize()
                .frame(width: length, height: Size.frameRail)
                .rotationEffect(.degrees(-90))
                .frame(width: Size.frameRail, height: length)
        }
        .padding(.top, Space.md)
        .frame(width: rect.width)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(title)
        .help(title)
    }

    private func head(title: String, tone: RGBA) -> some View {
        HStack(spacing: Space.md) {
            Circle().fill(tone.color).frame(width: Size.dot, height: Size.dot)
            if editing {
                KitTextField(L.s("ws.frame.rename"), text: $draft, autoFocus: true, id: "ws-frame-name") {
                    commit()
                }
                .frame(maxWidth: Size.frameName)
            } else {
                KitText(title, .smallStrong, truncation: .middle)
                    .onTapGesture(count: 2) {
                        draft = title
                        editing = true
                    }
            }
            KitText(L.f("ws.frame.count", frame.keys.count), .small, tone: .tertiary)
            Spacer(minLength: 0)
            IconButton(frame.folded ? .chevronDown : .chevronUp, label: L.s(frame.folded ? "ws.frame.unfold" : "ws.frame.fold"), size: .sm, id: "ws-frame-fold-\(frame.project)", action: onFold)
            MenuButton(.more, label: L.s("ws.frame.menu"), entries: menu)
        }
        .padding(.horizontal, Space.lg)
        .frame(height: CanvasGeometry.headHeight)
    }

    private func commit() {
        editing = false
        onChange(draft, frame.tone.map { Int($0) })
    }

    private var menu: [MenuEntry] {
        var out = [MenuEntry(id: "rename", title: L.s("ws.frame.rename"), icon: .rename) {
            draft = frame.name ?? (frame.project as NSString).lastPathComponent
            editing = true
        }]
        out.append(MenuEntry(id: "tone-auto", title: L.s("ws.frame.tone.auto"), icon: .grid, separatorBefore: true) { onChange(frame.name, nil) })
        for i in 0..<GroupTone.count {
            out.append(MenuEntry(id: "tone-\(i)", title: L.f("ws.frame.tone.n", i + 1), icon: .grid) { onChange(frame.name, i) })
        }
        return out
    }
}
