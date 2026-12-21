import SwiftUI
import OrreryBridge
import OrreryUI

struct DeviceAppDataView: View {
    @Bindable var model: DeviceAppDataModel
    let name: String
    let dismiss: () -> Void
    @State private var revealed: Set<String> = []

    var body: some View {
        DialogCard(.data, title: ToolTitle.text("appData.button", name), dismiss: dismiss, size: .xl, id: "device-app-data") {
            HStack(alignment: .bottom, spacing: Space.md) {
                PkgField(text: $model.pkg, valid: model.pkg.isEmpty || model.pkgReady, id: "device-app-data-pkg") { Task { await model.load() } }
                KitButton(L.s("devtools.data.load"), icon: .refresh, variant: .primary, disabled: !model.pkgReady || model.state.isLoading, id: "device-app-data-load") { Task { await model.load() } }
            }
            KitText(L.s("devtools.data.readOnly"), .caption, tone: .tertiary)
            listArea
        } footer: {
            ToolFooter(dismiss: dismiss, id: "device-app-data")
        }
    }

    @ViewBuilder private var listArea: some View {
        switch model.state {
        case .idle:
            EmptyState(.data, title: L.s("devtools.data.pick.title"), message: L.s("devtools.data.pick.message"))
                .frame(height: DeviceToolLayout.bodyHeight / 2)
        case .loading:
            ToolLoading(rows: 5, id: "device-app-data")
        case .failed(let m):
            ToolFailure(message: m, id: "device-app-data") { Task { await model.load() } }
        case .ready(let l):
            if let _ = model.openName { detail } else { listing(l) }
        }
    }

    @ViewBuilder private func listing(_ l: AppDataListing) -> some View {
        if l.databases.isEmpty && l.prefs.isEmpty {
            EmptyState(.data, title: L.s("devtools.data.empty.title"), message: L.s("devtools.data.empty.message"))
                .frame(height: DeviceToolLayout.bodyHeight / 2)
        } else {
            ScrollView(.vertical) {
                VStack(alignment: .leading, spacing: Space.lg) {
                    section(L.s("devtools.data.databases"), l.databases) { f in Task { await model.openDb(f.name) } }
                    section(L.s("devtools.data.prefs"), l.prefs) { f in Task { await model.openPrefs(f.name) } }
                    if l.skipped > 0 { KitText(L.f("devtools.data.skipped", l.skipped), .caption, tone: .tertiary) }
                }
            }
            .frame(maxHeight: DeviceToolLayout.bodyHeight)
        }
    }

    @ViewBuilder private func section(_ title: String, _ files: [AppDataFile], open: @escaping (AppDataFile) -> Void) -> some View {
        if !files.isEmpty {
            VStack(alignment: .leading, spacing: Space.xs) {
                KitText(title, .bodyStrong)
                Card(spacing: 0) {
                    ForEach(files) { f in
                        HStack(spacing: Space.md) {
                            KitIcon(.file, tone: .secondary)
                            KitText(f.name, .body).frame(maxWidth: .infinity, alignment: .leading)
                            if f.wal { Chip(L.s("devtools.data.wal"), tone: .secondary) }
                            KitText(ToolFormat.bytes(f.size), .small, tone: .tertiary)
                            KitButton(L.s("devtools.data.open"), icon: .read, id: "device-app-data-open-\(f.name)") { open(f) }
                        }
                        .frame(minHeight: Size.row)
                        .padding(.horizontal, Space.md)
                        .accessibilityElement(children: .contain)
                    }
                }
            }
        }
    }

    @ViewBuilder private var detail: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            ToolHeaderRow(model.openName ?? "") {
                KitButton(L.s("devtools.data.back"), icon: .up, id: "device-app-data-back") { Task { await model.closeDetail() } }
            }
            switch model.detail {
            case .idle, .loading:
                ToolLoading(rows: 5, id: "device-app-data-detail")
            case .failed(let m):
                ToolFailure(message: m, id: "device-app-data-detail") { Task { await model.reopen() } }
            case .ready(let d):
                detailBody(d)
            }
        }
    }

    private func revealButton(_ key: String) -> some View {
        let shown = revealed.contains(key)
        return IconButton(shown ? .shareOn : .read, label: L.f(shown ? "devtools.data.hideValue" : "devtools.data.showValue", key), size: .xs, id: "device-app-data-reveal-\(key)") {
            if shown { revealed.remove(key) } else { revealed.insert(key) }
        }
    }

    @ViewBuilder private func detailBody(_ d: AppDataDetail) -> some View {
        switch d.kind {
        case .prefs(let entries):
            if entries.isEmpty {
                EmptyState(.file, title: L.s("devtools.data.prefsEmpty.title"), message: L.s("devtools.data.prefsEmpty.message"))
                    .frame(height: DeviceToolLayout.bodyHeight / 2)
            } else {
                ScrollView(.vertical) {
                    Card(spacing: 0) {
                        ForEach(entries) { e in
                            HStack(alignment: .top, spacing: Space.md) {
                                KitText(e.key, .small).frame(width: DeviceToolLayout.keyColumn, alignment: .leading)
                                Chip(e.type, tone: .secondary)
                                KitText(e.sensitive && !revealed.contains(e.key) ? String(repeating: "\u{2022}", count: 8) : e.value, .small, tone: .secondary, lines: 3).frame(maxWidth: .infinity, alignment: .leading)
                                if e.sensitive { revealButton(e.key) }
                            }
                            .padding(.horizontal, Space.md)
                            .padding(.vertical, Space.xs)
                            .accessibilityElement(children: .combine)
                        }
                    }
                }
                .frame(maxHeight: DeviceToolLayout.bodyHeight)
            }
        case .db(_, let tables, let frames):
            if frames > 0 { KitText(L.f("devtools.data.walFrames", frames), .caption, tone: .tertiary) }
            ScrollView(.vertical) {
                Card(spacing: 0) {
                    ForEach(tables) { t in
                        HStack(spacing: Space.md) {
                            KitIcon(.list, tone: .secondary)
                            KitText(t.name, .body).frame(maxWidth: .infinity, alignment: .leading)
                            Chip(t.type, tone: .secondary)
                            KitText(t.rows.map { L.f("devtools.data.rows", ToolInt.count($0)) } ?? "-", .small, tone: .tertiary)
                        }
                        .frame(minHeight: Size.row)
                        .padding(.horizontal, Space.md)
                        .accessibilityElement(children: .combine)
                    }
                }
            }
            .frame(maxHeight: DeviceToolLayout.bodyHeight)
        }
    }
}
