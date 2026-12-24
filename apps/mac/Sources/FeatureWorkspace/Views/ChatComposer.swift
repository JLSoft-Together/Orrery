import SwiftUI
import OrreryBridge
import OrreryUI

struct ChatComposer: View {
    let session: SessionRef?
    let block: ChatBlock?
    let send: ChatSend
    @State private var text: String
    @State private var sending = false
    @State private var result: ChatSendResult?

    init(session: SessionRef?, block: ChatBlock?, send: @escaping ChatSend) {
        self.session = session
        self.block = block
        self.send = send
        _text = State(initialValue: ChatDrafts.shared.text(session))
    }

    private var ready: Bool {
        !sending && block == nil && !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    var body: some View {
        VStack(alignment: .leading, spacing: Dim.Composer.gap) {
            KitTextArea(
                L.s("chat.composer.placeholder"), text: $text, disabled: block?.locksField ?? false, id: "chat-composer",
                minLines: 2, maxLines: Dim.Composer.maxLines, enterSubmits: true, submit: submit
            )
            HStack(spacing: Dim.ChatSend.chipGap) {
                note
                Spacer(minLength: 0)
                ComposerSendButton(label: L.s("chat.composer.send"), enabled: ready, action: submit)
            }
        }
        .padding(Dim.Composer.pad)
        .elevation(.raised, surface: .raised, radius: Dim.Composer.radius)
        .onChange(of: text) { _, next in
            ChatDrafts.shared.set(next, for: session)
            if !next.isEmpty { result = nil }
        }
    }

    @ViewBuilder private var note: some View {
        if sending {
            KitText(L.s("chat.send.sending"), .caption, tone: .tertiary)
        } else if let key = result?.noteKey {
            KitText(L.s(key), .caption, tone: .status(.waiting), lines: 2)
        } else if let block {
            KitText(L.s(block.key), .caption, tone: .tertiary, lines: 2)
        }
    }

    private func submit() {
        guard ready else { return }
        let draft = text
        sending = true
        result = nil
        Task {
            let outcome = await send(draft)
            sending = false
            result = outcome
            guard outcome.clearsDraft, ChatDrafts.shared.text(session) == draft else { return }
            text = ""
            ChatDrafts.shared.set("", for: session)
        }
    }
}
