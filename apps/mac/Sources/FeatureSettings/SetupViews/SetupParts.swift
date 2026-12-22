import SwiftUI
import OrreryBridge
import OrreryUI

struct SetupNoteLine: View {
    let desk: SetupDesk

    var body: some View {
        if let n = desk.note {
            InlineNote(Self.text(n), tone: .status(n.ok ? .done : .error), icon: n.ok ? .done : .error)
                .padding(.vertical, Space.sm)
        }
    }

    static func text(_ n: SetupNote) -> String {
        let main = n.arg.map { L.f(n.key, $0) } ?? L.s(n.key)
        guard let detail = n.detail, !detail.isEmpty else { return main }
        return "\(main). \(detail)"
    }
}

struct SetupGate<Content: View>: View {
    let store: SettingsChannelStore
    let channel: String
    var rows = 3
    @ViewBuilder let content: () -> Content

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            switch store.load(channel) {
            case .ready: content()
            case .failed(let e):
                HStack(spacing: Space.md) {
                    ChannelErrorNote(error: e)
                    KitButton(L.s("action.retry"), icon: .refresh, id: "settings-retry-\(channel)") { Task { await store.fetch(channel) } }
                }
            case .idle, .loading: ShimmerRows(count: rows)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

struct SetupAskRow: View {
    let text: String
    let yes: String
    let id: String
    var disabled = false
    let confirm: () -> Void
    let cancel: () -> Void

    var body: some View {
        HStack(spacing: Space.md) {
            InlineNote(text, tone: .status(.waiting), icon: .shield)
            KitButton(L.s("action.cancel"), id: "\(id)-no", action: cancel)
            KitButton(yes, icon: .trash, variant: .danger, disabled: disabled, id: "\(id)-yes", action: confirm)
        }
        .padding(.vertical, Space.sm)
    }
}

struct SetupHead: View {
    let title: String

    init(_ title: String) { self.title = title }

    var body: some View {
        KitText(title, .bodyStrong)
            .accessibilityAddTraits(.isHeader)
            .padding(.top, Space.md)
    }
}

struct SetupHint: View {
    let text: String
    var lines = 3

    init(_ text: String, lines: Int = 3) {
        self.text = text
        self.lines = lines
    }

    var body: some View {
        KitText(text, .small, tone: .tertiary, lines: lines)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.vertical, Space.sm)
    }
}
