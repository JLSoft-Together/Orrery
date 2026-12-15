import SwiftUI
import OrreryBridge
import OrreryUI

public struct ChatView: View {
    let items: [ChatItem]

    public init(items: [ChatItem]) {
        self.items = items
    }

    public var body: some View {
        VStack(spacing: 0) {
            if items.isEmpty {
                EmptyState(.chat, title: L.s("chat.empty.title"), message: L.s("chat.empty.message"))
            } else {
                KitList(items, spacing: Space.lg, anchorBottom: true) { item in
                    ChatRow(item: item)
                        .padding(.horizontal, Space.x3)
                }
                .padding(.vertical, Space.xxl)
            }
            PromptBox(placeholder: L.s("chat.composer.placeholder")) {
                Chip(L.s("chat.composer.file"), icon: .at)
                Chip(L.s("chat.composer.command"), icon: .slash)
                Spacer()
                KitText(L.s("chat.composer.readonly"), .caption, tone: .tertiary)
                KitButton(L.s("chat.composer.send"), icon: .send, variant: .primary, disabled: true) {}
            }
            .padding(.horizontal, Space.xxl)
            .padding(.bottom, Space.xl)
        }
        .kitSurface(.surface)
    }
}

struct ChatRow: View {
    let item: ChatItem

    var body: some View {
        switch item.kind {
        case .prompt(let text):
            HStack(alignment: .top, spacing: Space.lg) {
                KitIcon(.person, size: .sm, tone: .secondary)
                    .frame(width: Size.avatar, height: Size.avatar)
                    .elevation(.hairline, surface: .clear, radius: Radius.control)
                KitText(text, .body, lines: nil)
                    .textSelection(.enabled)
                    .padding(.horizontal, Space.xl)
                    .padding(.vertical, Space.md)
                    .elevation(.flat, surface: .selected)
            }
        case .tool(let name, let detail, let failed):
            HStack(spacing: Space.sm) {
                Chip(detail.map { "\(name)  \($0)" } ?? name, icon: failed ? .toolFailed : .tool, tone: failed ? .status(.error) : .secondary, mono: detail != nil)
                if failed { KitText(L.s("chat.tool.failed"), .small, tone: .status(.error)) }
            }
            .padding(.leading, Space.x5)
        case .tools(let names):
            HStack(spacing: Space.sm) {
                KitIcon(.tool, size: .sm, tone: .tertiary)
                KitText(names.joined(separator: ", "), .small, tone: .secondary)
                Tag("\(names.count)")
            }
            .padding(.leading, Space.x5)
        case .agent(let name, let status):
            HStack(spacing: Space.md) {
                StatusIcon(status)
                KitText(L.s("chat.subagent"), .small, tone: .tertiary)
                KitText(name, .small)
                KitText(L.s(status.labelKey), .small, tone: .status(status))
            }
            .padding(.leading, Space.x5)
        case .note(let kind):
            KitText(L.s("chat.note.\(kind)"), .caption, tone: .tertiary).padding(.leading, Space.x5)
        case .needsYou(let reason):
            Panel {
                VStack(alignment: .leading, spacing: Space.md) {
                    HStack(spacing: Space.sm) {
                        StatusBadge(.waiting)
                        if !reason.isEmpty { Tag(reason) }
                    }
                    KitText(L.s("chat.needs.hint"), .small, tone: .secondary)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .frame(maxWidth: Size.readable, alignment: .leading)
            .padding(.leading, Space.x5)
        }
    }
}
