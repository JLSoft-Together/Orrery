import SwiftUI
import OrreryBridge
import OrreryUI

struct CommentBar: View {
    let model: CommentsModel
    let targets: [CommentTarget]
    let input: any PaneInput

    var body: some View {
        if !model.items.isEmpty || model.note != nil {
            HStack(spacing: Space.md) {
                KitIcon(.comment, size: .md, tone: .accent)
                KitText(L.f("comments.count", model.items.count), .smallStrong)
                if let note = model.note {
                    KitText(note.text, .small, tone: note.error ? .status(.error) : .secondary, lines: 2)
                }
                Spacer(minLength: Space.md)
                if !model.items.isEmpty {
                    KitButton(L.s("comments.clear"), variant: .ghost) { model.clearAll() }
                    send
                }
            }
            .padding(.horizontal, Space.lg)
            .frame(minHeight: Size.paneHead)
            .hairline(.top)
        }
    }

    @ViewBuilder private var send: some View {
        if targets.count == 1, let t = targets.first {
            KitButton(L.s("comments.send"), icon: .send, variant: .primary, disabled: model.sending) {
                Task { await model.send(to: t, input: input) }
            }
            .help(L.f("comments.send.help", t.title))
        } else {
            KitMenuButton(L.s("comments.send"), icon: .send, variant: .primary, disabled: model.sending || targets.isEmpty, entries: targets.map { t in
                MenuEntry(id: t.id, title: t.title, icon: .terminal) { Task { await model.send(to: t, input: input) } }
            })
            .help(targets.isEmpty ? L.s("comments.send.none") : L.s("comments.send.pick"))
        }
    }
}
