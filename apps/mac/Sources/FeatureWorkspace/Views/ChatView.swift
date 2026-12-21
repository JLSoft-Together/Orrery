import SwiftUI
import OrreryBridge
import OrreryUI

public struct ChatView: View {
    let items: [ChatItem]
    let session: SessionRef?
    let viewChanges: () -> Void
    let focus: PlanFocus
    @State private var scroll: ScrollRequest<String>?

    public init(items: [ChatItem], session: SessionRef? = nil, focus: PlanFocus = .shared, viewChanges: @escaping () -> Void = {}) {
        self.items = items
        self.session = session
        self.focus = focus
        self.viewChanges = viewChanges
    }

    private func consumeFocus() {
        guard let session, let request = focus.consume(for: session), let id = ChatTimeline.lastPlanItemId(in: items) else { return }
        scroll = ScrollRequest(id: id, serial: request.serial)
    }

    public var body: some View {
        GeometryReader { geo in
            let column = ChatMetrics.column(width: geo.size.width)
            VStack(spacing: 0) {
                if items.isEmpty {
                    EmptyState(.chat, title: L.s("chat.empty.title"), message: L.s("chat.empty.message"))
                } else {
                    KitList(items, spacing: Dim.Chat.rowGap, anchorBottom: true, scrollTo: scroll) { item in
                        ChatRow(item: item, column: column, viewChanges: viewChanges)
                            .frame(width: column, alignment: .leading)
                            .frame(maxWidth: .infinity)
                    }
                    .padding(.vertical, Space.xxl)
                }
                composer
                    .frame(width: column)
                    .padding(.top, Dim.Composer.dockPadTop)
                    .padding(.bottom, Dim.Composer.dockPadBottom)
            }
            .frame(maxWidth: .infinity)
        }
        .kitSurface(.surface)
        .onChange(of: focus.request) { consumeFocus() }
        .task { consumeFocus() }
    }

    private var composer: some View {
        PromptBox(placeholder: L.s("chat.composer.placeholder")) {
            Chip(L.s("chat.composer.file"), icon: .at)
            Chip(L.s("chat.composer.command"), icon: .slash)
            Spacer()
            KitText(L.s("chat.composer.readonly"), .caption, tone: .tertiary)
            ComposerSendButton(label: L.s("chat.composer.send"), enabled: false) {}
        }
    }
}

struct ChatRow: View {
    let item: ChatItem
    var column: CGFloat = Dim.Chat.column
    var viewChanges: () -> Void = {}

    var body: some View {
        switch item.kind {
        case .prompt(let text):
            KitText(text, .bodyLarge, lines: nil)
                .lineSpacing(ChatMetrics.lineSpacing)
                .textSelection(.enabled)
                .padding(.horizontal, Dim.Chat.userPadX)
                .padding(.vertical, Dim.Chat.userPadY)
                .elevation(.flat, surface: .selected, radius: Dim.Chat.userRadius)
                .frame(maxWidth: ChatMetrics.userMax(column: column), alignment: .trailing)
                .frame(maxWidth: .infinity, alignment: .trailing)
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
        case .plan(let model):
            PlanCardView(model)
                .frame(maxWidth: Dim.Chat.column, alignment: .leading)
                .padding(.leading, Space.x5)
        case .changedFiles(let model):
            ChangedFilesView(model, viewChanges: viewChanges)
                .frame(maxWidth: Dim.Chat.column, alignment: .leading)
                .padding(.leading, Space.x5)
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
            .frame(maxWidth: Dim.Chat.column, alignment: .leading)
            .padding(.leading, Space.x5)
        }
    }
}
