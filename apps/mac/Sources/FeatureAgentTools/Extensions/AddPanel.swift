import SwiftUI
import OrreryUI

struct McpCatalogList: View {
    @Bindable var model: ExtensionsModel
    let status: ExtStatus?
    let servers: [McpServer]

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            ToolHeading(L.s("m13.ext.mcpCatalog"))
            ToolHint(L.s("m13.ext.mcpCatalogHint"))
            ForEach(McpEntry.all) { entry in
                VStack(alignment: .leading, spacing: Space.xs) {
                    ToolRow(title: entry.name, detail: L.f("m9.ext.source", entry.vendor, entry.source)) {
                        if entry.scopes == ["user"] { Tag(L.s("m13.ext.userOnly")) }
                        ForEach(missing(entry), id: \.self) { Tag("\($0): \(L.s("m9.ext.missing"))", tone: .status(.waiting)) }
                    } trailing: {
                        if entry.installed(servers) {
                            Tag(L.s("m9.ext.isInstalled"), tone: .status(.done))
                        } else {
                            KitButton(L.s(label(entry)), icon: .importFile, disabled: model.busy != nil || status?.cli != true) {
                                if entry.fields.isEmpty { Task { await model.install(entry) } } else { model.openForm(entry) }
                            }
                        }
                    }
                    if model.openEntry == entry.id { fields(entry) }
                }
            }
        }
    }

    private func label(_ entry: McpEntry) -> String {
        if model.busy == entry.id { return "m9.ext.installing" }
        return entry.fields.isEmpty ? "m9.ext.install" : "m13.ext.setUp"
    }

    private func missing(_ entry: McpEntry) -> [String] {
        guard let status else { return [] }
        let have = ["node": status.node, "uv": status.uv, "docker": status.docker]
        return entry.prereqs.filter { have[$0] == false }
    }

    private func fields(_ entry: McpEntry) -> some View {
        VStack(alignment: .leading, spacing: Space.md) {
            ForEach(entry.fields) { f in
                FieldGroup(f.required ? f.key : L.f("m13.ext.optional", f.key)) {
                    let text = Binding(get: { model.values[f.key] ?? "" }, set: { model.values[f.key] = $0 })
                    if f.secret {
                        KitSecretField(f.key, text: text, id: "mcp-\(entry.id)-\(f.key)")
                    } else {
                        KitTextField(f.fallback.isEmpty ? f.key : f.fallback, text: text)
                    }
                }
            }
            if let bad = model.invalid { InlineNote(L.f("m13.ext.badField", bad), tone: .status(.error), icon: .toolFailed) }
            HStack(spacing: Space.md) {
                Spacer(minLength: 0)
                KitButton(L.s("action.cancel")) { model.openForm(entry) }
                KitButton(L.s("m9.ext.install"), icon: .importFile, variant: .primary, disabled: model.busy != nil) { Task { await model.install(entry) } }
            }
        }
        .padding(Space.xl)
        .elevation(.hairline, surface: .sunken, radius: Radius.card)
    }
}

struct SourceAddForm: View {
    @Bindable var model: ExtensionsModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            ToolHeading(L.s("m13.ext.custom"))
            ToolHint(L.s("m13.ext.customHint"))
            Segmented(SourceKind.allCases.map { ($0, L.s("m13.ext.kind.\($0.rawValue)")) }, selection: $model.form.kind, label: L.s("m13.ext.custom"), id: "ext-source-kind")
            switch model.form.kind {
            case .marketplace:
                FieldGroup(L.s("m13.ext.repo")) { KitTextField("owner/repo", text: $model.form.repo) }
            case .plugin:
                FieldGroup(L.s("m13.ext.pluginId")) { KitTextField("name@marketplace", text: $model.form.plugin) }
            case .mcp:
                FieldGroup(L.s("m13.ext.name")) { KitTextField("my-server", text: $model.form.name) }
                FieldGroup("URL") { KitTextField("https://example.com/mcp", text: $model.form.url) }
                FieldGroup(L.s("m13.ext.header")) { KitSecretField("Authorization: Bearer ...", text: $model.form.header, id: "ext-source-header") }
            }
            if let bad = model.sourceInvalid {
                InlineNote(L.s("m13.ext.bad.\(bad)"), tone: .status(.error), icon: .toolFailed)
            }
            HStack(spacing: Space.md) {
                Spacer(minLength: 0)
                KitButton(L.s(model.busy == "source" ? "m9.ext.installing" : "m13.ext.add"), icon: .plus, disabled: model.busy != nil) { Task { await model.addSource() } }
            }
            if let offers = model.offers { offered(offers) }
        }
    }

    @ViewBuilder private func offered(_ offers: PluginOffers) -> some View {
        ToolHint(L.f("m13.ext.offers", offers.marketplace, offers.plugins.count))
        ForEach(offers.plugins) { p in
            ToolRow(title: p.name, detail: p.note.isEmpty ? p.id : "\(p.id): \(p.note)") {
                EmptyView()
            } trailing: {
                KitButton(L.s(model.busy == p.id ? "m9.ext.installing" : "m9.ext.install"), icon: .importFile, disabled: model.busy != nil) {
                    Task { await model.installOffered(p) }
                }
            }
        }
    }
}
