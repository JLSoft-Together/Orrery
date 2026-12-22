import SwiftUI
import AppKit
import OrreryBridge
import OrreryUI

public struct HttpSidecar<Content: View>: View {
    let model: FilesModel
    let content: Content
    @State private var panel: HttpPanelModel?

    public init(model: FilesModel, @ViewBuilder content: () -> Content) {
        self.model = model
        self.content = content()
    }

    private var supported: Bool { model.viewer == .text && HttpPanelModel.supports(model.openPath) }

    public var body: some View {
        VStack(spacing: 0) {
            if supported, let panel {
                HStack(spacing: Space.md) {
                    Spacer(minLength: 0)
                    KitButton(L.s("files.http.tip"), icon: .send, id: "files-http-toggle") { Task { await panel.toggle() } }
                }
                .padding(.horizontal, Space.md)
                .padding(.vertical, Space.xs)
            }
            HStack(spacing: 0) {
                content.frame(maxWidth: .infinity, maxHeight: .infinity)
                if supported, let panel, panel.open {
                    HttpPanel(panel: panel, model: model)
                        .frame(width: Size.filesTree)
                }
            }
        }
        .onAppear { if panel == nil { panel = model.makeHttpPanel() } }
        .task(id: "\(model.openPath ?? "")|\(model.textRevision)|\(model.edit?.state.revision ?? 0)|\(panel?.open == true)") {
            guard let panel else { return }
            await panel.show(supported ? model.openPath : nil)
            guard supported, panel.open else { return }
            await panel.parse(model.currentText)
        }
        .onDisappear {
            Task { await panel?.cancel() }
        }
    }
}

struct HttpPanel: View {
    @Bindable var panel: HttpPanelModel
    let model: FilesModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            head
            ScrollView(.vertical) {
                VStack(alignment: .leading, spacing: Space.sm) {
                    if panel.items.isEmpty {
                        KitText(L.s("files.http.none"), .caption, tone: .tertiary, lines: 3)
                    }
                    ForEach(Array(panel.items.prefix(HttpPanelModel.requestsShown).enumerated()), id: \.offset) { i, r in
                        row(i, r)
                    }
                    if !panel.missing.isEmpty {
                        InlineNote(L.s("files.http.missing").replacingOccurrences(of: "{names}", with: panel.missing.joined(separator: ", ")), tone: .status(.waiting), icon: .waiting)
                    }
                    if let o = panel.outcome { result(o) }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
        .padding(Space.md)
        .kitSurface(.surface)
    }

    private var head: some View {
        VStack(alignment: .leading, spacing: Space.xs) {
            HStack(spacing: Space.md) {
                KitText(L.s("files.http.title"), .bodyStrong)
                Spacer(minLength: 0)
                IconButton(.refresh, label: L.s("files.http.reloadEnv")) { Task { await panel.reloadEnv() } }
            }
            if !panel.envs.isEmpty {
                KitText(L.s("files.http.env"), .caption, tone: .tertiary)
                Segmented(panel.envs.map { ($0, $0) }, selection: Binding(get: { panel.env ?? "" }, set: { panel.pick($0) }))
            }
        }
    }

    private func row(_ i: Int, _ r: HttpItem) -> some View {
        let busy = panel.sending == i
        return HStack(spacing: Space.md) {
            KitText(r.method, .caption, tone: .accent)
            KitText(r.label, .small, truncation: .middle)
                .frame(maxWidth: .infinity, alignment: .leading)
            IconButton(busy ? .stop : .send, label: L.s(busy ? "files.http.cancel" : "files.http.send")) {
                Task {
                    if busy {
                        await panel.cancel()
                    } else {
                        await panel.send(i, text: model.currentText)
                    }
                }
            }
            .disabled(panel.sending != nil && !busy)
        }
        .frame(height: Size.row)
    }

    @ViewBuilder private func result(_ o: HttpOutcomeInfo) -> some View {
        switch o {
        case .failed(let key):
            InlineNote(L.s(key), tone: .status(.error), icon: .error)
        case .reply(let r):
            let tone: Tone = r.tone == "error" ? .status(.error) : r.tone == "warning" ? .status(.waiting) : r.tone == "redirect" ? .secondary : .status(.done)
            HStack(spacing: Space.md) {
                Chip("\(r.status) \(r.statusText)", icon: r.tone == "error" ? .error : r.tone == "warning" ? .waiting : .done, tone: tone)
                KitText("\(r.timeMs) ms, \(Self.size(r.size))", .caption, tone: .tertiary)
                if r.truncated { KitText(L.s("files.http.truncated"), .caption, tone: .tertiary) }
            }
            HStack(spacing: Space.md) {
                Segmented([(HttpPanelTab.body, L.s("files.http.body")), (.headers, L.s("files.http.headers").replacingOccurrences(of: "{n}", with: "\(r.headers.count)"))], selection: $panel.tab)
                Spacer(minLength: 0)
                IconButton(.copy, label: L.s("files.http.copy")) {
                    NSPasteboard.general.clearContents()
                    NSPasteboard.general.setString(r.body, forType: .string)
                }
            }
            if panel.tab == .headers {
                ForEach(Array(r.headers.enumerated()), id: \.offset) { _, h in
                    KitText("\(h.0): \(h.1)", .monoSmall, tone: .secondary, lines: 4)
                }
            } else if r.binary {
                KitText(L.s("files.http.binary").replacingOccurrences(of: "{size}", with: Self.size(r.size)), .caption, tone: .tertiary)
            } else {
                Text(r.body)
                    .font(TypeStyle.monoSmall.font)
                    .textSelection(.enabled)
                    .fixedSize(horizontal: false, vertical: true)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
    }

    static func size(_ bytes: Int64) -> String {
        ByteCountFormatter.string(fromByteCount: bytes, countStyle: .file)
    }
}
