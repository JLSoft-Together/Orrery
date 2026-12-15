import SwiftUI
import OrreryBridge
import OrreryUI

struct ChannelGate<Content: View>: View {
    let load: Load<JSONValue>
    @ViewBuilder let content: (JSONValue?) -> Content

    var body: some View {
        switch load {
        case .ready(let v): content(v)
        case .failed(let e): ChannelErrorNote(error: e)
        case .idle, .loading: ShimmerRows(count: 2)
        }
    }
}

struct ChannelErrorNote: View {
    let error: ChannelError

    var body: some View {
        let detail = error.detail
        InlineNote(detail.isEmpty ? L.s(error.key) : "\(L.s(error.key)) \(detail)", tone: .tertiary, icon: .offline)
            .padding(.vertical, Space.sm)
    }
}

struct StatusLine: View {
    let store: SettingsChannelStore

    var body: some View {
        if let e = store.error {
            ChannelErrorNote(error: e)
        } else if let busy = store.busy {
            InlineNote(L.f("set.busy", busy), tone: .tertiary, icon: .refresh)
        } else if let key = store.noteKey {
            InlineNote(L.s(key), tone: .tertiary, icon: .done)
        }
    }
}

struct YesNo: View {
    let on: Bool

    var body: some View {
        Chip(L.s(on ? "set.yes" : "set.no"), icon: on ? .done : .idle, tone: on ? .status(.done) : .tertiary)
    }
}

struct ValueRow: View {
    let title: String
    let value: String
    var detail: String?

    var body: some View {
        SettingsRow(title, detail: detail) { KitText(value, .mono, tone: .secondary) }
    }
}

struct PendingConfirm: Identifiable {
    let id = UUID()
    var title: String
    var message: String
    var confirmTitle: String
    var run: @MainActor () async -> Void
}

struct ConfirmHost: View {
    @Binding var pending: PendingConfirm?

    var body: some View {
        if let p = pending {
            ConfirmCard(.shield, title: p.title, message: p.message, confirmTitle: p.confirmTitle, destructive: false) {
                pending = nil
                Task { await p.run() }
            } cancel: {
                pending = nil
            }
            .padding(.vertical, Space.md)
        }
    }
}
