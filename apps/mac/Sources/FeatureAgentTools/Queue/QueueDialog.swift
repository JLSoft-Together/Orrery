import SwiftUI
import OrreryBridge
import OrreryUI

public struct QueueDialog: View {
    let store: PromptQueueStore
    let paneKey: String
    let title: String
    let fill: (String) -> Void
    let dismiss: () -> Void
    @State private var text = ""
    @State private var rejected = false
    @State private var twin: Int?

    public init(store: PromptQueueStore, paneKey: String, title: String, fill: @escaping (String) -> Void, dismiss: @escaping () -> Void) {
        self.store = store
        self.paneKey = paneKey
        self.title = title
        self.fill = fill
        self.dismiss = dismiss
    }

    public var body: some View {
        let q = store.queue(paneKey)
        DialogCard(.queue, title: L.f("tools.queue.title", title), dismiss: dismiss) {
            VStack(alignment: .leading, spacing: Space.md) {
                KitTextArea(L.s("tools.queue.placeholder"), text: $text, disabled: q.items.count >= PaneQueue.maxItems, submit: add)
                HStack(spacing: Space.md) {
                    KitText(L.f("tools.queue.count", q.items.count, PaneQueue.maxItems), .small, tone: .tertiary)
                    if rejected { KitText(L.s("tools.queue.rejected"), .small, tone: .status(.error)) }
                    Spacer(minLength: 0)
                    KitButton(L.s("tools.queue.add"), icon: .plus, variant: .primary, disabled: text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty, action: add)
                }
            }
            if let twin {
                InlineNote(L.f("m13.dup.queue", twin), tone: .status(.waiting), icon: .info)
                HStack(spacing: Space.md) {
                    Spacer(minLength: 0)
                    KitButton(L.s("m13.dup.skip")) {
                        self.twin = nil
                        text = ""
                    }
                    KitButton(L.s("m13.dup.queueAgain"), action: append)
                }
            }
            SettingsRow(L.s("tools.queue.pause"), detail: L.s("tools.queue.pauseDetail")) {
                KitToggle(L.s("tools.queue.pause"), isOn: Binding(get: { store.queue(paneKey).paused }, set: { store.setPaused(paneKey, $0) }))
            }
            if q.items.isEmpty {
                EmptyState(.queue, title: L.s("tools.queue.empty.title"), message: L.s("tools.queue.empty.message"))
            } else {
                ScrollView(.vertical) {
                    LazyVStack(spacing: Space.xxs) {
                        ForEach(Array(q.items.enumerated()), id: \.element.id) { i, item in
                            ListRow(item.text.replacingOccurrences(of: "\n", with: " "), onTap: {}) {
                                KitText(String(i + 1), .monoSmall, tone: .tertiary)
                            } trailing: {
                                IconButton(.up, label: L.s("tools.queue.up")) { store.move(paneKey, id: item.id, by: -1) }.disabled(i == 0)
                                IconButton(.down, label: L.s("tools.queue.down")) { store.move(paneKey, id: item.id, by: 1) }.disabled(i == q.items.count - 1)
                                IconButton(.trash, label: L.s("tools.queue.remove")) { store.remove(paneKey, id: item.id) }
                            }
                            .tabStop(false)
                        }
                    }
                }
                .frame(maxHeight: Size.queueList)
            }
        } footer: {
            KitText(L.s("tools.queue.noEnter"), .caption, tone: .tertiary)
            Spacer(minLength: 0)
            KitButton(L.s("tools.queue.fillNow"), icon: .send, disabled: q.items.isEmpty) {
                if store.fillNow(paneKey, fill: fill) { dismiss() }
            }
            KitButton(L.s("action.close"), key: .cancel, action: dismiss)
        }
    }

    private func add() {
        twin = store.queue(paneKey).position(of: text)
        if twin == nil { append() }
    }

    private func append() {
        twin = nil
        rejected = !store.add(paneKey, text: text)
        if !rejected { text = "" }
    }
}
