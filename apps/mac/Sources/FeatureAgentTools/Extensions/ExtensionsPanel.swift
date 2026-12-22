import SwiftUI
import OrreryUI

struct ExtensionsPanel: View {
    @Bindable var model: ExtensionsModel

    var body: some View {
        ToolScroll {
            if let f = model.fail { ToolFailure(fail: f) }
            if model.busy != nil { InlineNote(L.s("m9.ext.busy"), tone: .accent, icon: .info) }
            if model.added { InlineNote(L.s("m13.ext.added"), tone: .status(.done), icon: .check) }
            ToolHeading(L.s("m9.ext.installed"))
            ToolLoad(state: model.status, retry: { Task { await model.loadStatus() } }) { status($0) }
            ToolHeading(L.s("m9.mcp.title"))
            ToolHint(L.s("m9.mcp.hint"))
            ToolLoad(state: model.mcp, rows: 2, retry: { Task { await model.loadMcp(fresh: true) } }) { mcp($0) }
            McpCatalogList(model: model, status: model.status.value, servers: model.mcp.value ?? [])
            SourceAddForm(model: model)
            HooksPanel(model: model)
        }
        .onDisappear { model.dropSecrets() }
    }

    @ViewBuilder private func status(_ s: ExtStatus) -> some View {
        if !s.cli { InlineNote(L.s("m9.err.noCli"), tone: .status(.error), icon: .toolFailed) }
        HStack(spacing: Space.sm) {
            prereq("node", s.node)
            prereq("uv", s.uv)
            prereq("docker", s.docker)
            Spacer(minLength: 0)
            KitText(L.f("m9.ext.counts", s.userSkills, s.projectSkills, s.marketplaces.count), .small, tone: .tertiary)
        }
        if s.plugins.isEmpty { ToolHint(L.s("m9.ext.noPlugins")) }
        ForEach(s.plugins, id: \.key) { p in
            ToolRow(title: p.name, mono: true) {
                Tag(scopeLabel(p.scope))
                Tag(L.s(p.enabled ? "m9.on" : "m9.off"), tone: p.enabled ? .status(.done) : .tertiary)
            } trailing: {
                KitButton(L.s("m9.ext.remove"), icon: .trash, disabled: model.busy != nil) { Task { await model.remove(p) } }
            }
        }
        catalog(s)
    }

    @ViewBuilder private func catalog(_ s: ExtStatus) -> some View {
        ToolHeading(L.s("m9.ext.catalog"))
        ToolHint(L.s("m9.ext.catalogHint"))
        Segmented([("user", L.s("m9.scope.user")), ("project", L.s("m9.scope.project")), ("local", L.s("m9.scope.local"))], selection: $model.installScope, label: L.s("m9.ext.scope"))
        ForEach(CatalogEntry.all) { entry in
            VStack(alignment: .leading, spacing: Space.xs) {
                ToolRow(title: entry.name, detail: L.f("m9.ext.source", entry.vendor, "github.com/\(entry.repo)")) {
                    EmptyView()
                } trailing: {
                    if entry.installed(s.plugins) {
                        Tag(L.s("m9.ext.isInstalled"), tone: .status(.done))
                    } else {
                        KitButton(L.s(model.busy == entry.id ? "m9.ext.installing" : "m9.ext.install"), icon: .importFile, disabled: model.busy != nil || !s.cli) {
                            Task { await model.install(entry) }
                        }
                    }
                }
                if !entry.installed(s.plugins) {
                    ToolMono(text: entry.commands(scope: model.installScope, known: s.marketplaces).joined(separator: "\n"), lines: 10)
                }
            }
        }
    }

    @ViewBuilder private func mcp(_ servers: [McpServer]) -> some View {
        KitButton(L.s("m9.mcp.check"), icon: .refresh) { Task { await model.loadMcp(fresh: true) } }
        if servers.isEmpty { ToolHint(L.s("m9.mcp.empty")) }
        ForEach(servers) { m in
            ToolRow(title: m.name, detail: m.plugin ?? "", mono: true) {
                stateTag(m.state)
                ForEach(m.scopes, id: \.self) { Tag(scopeLabel($0)) }
            } trailing: {
                if m.needsLogin {
                    KitButton(L.s("m9.mcp.login"), icon: .send, disabled: model.busy != nil) { model.askLogin(m.name) }
                }
                ForEach(m.removableScopes, id: \.self) { scope in
                    KitButton(L.f("m9.mcp.removeFrom", scopeLabel(scope)), icon: .trash, disabled: model.busy != nil) { Task { await model.removeMcp(m, scope: scope) } }
                }
            }
        }
    }

    private func prereq(_ name: String, _ on: Bool) -> some View {
        Tag("\(name): \(L.s(on ? "m9.ext.found" : "m9.ext.missing"))", tone: on ? .status(.done) : .tertiary)
    }

    private func scopeLabel(_ scope: String) -> String {
        ["user", "project", "local"].contains(scope) ? L.s("m9.scope.\(scope)") : scope
    }

    @ViewBuilder private func stateTag(_ state: String) -> some View {
        switch state {
        case "connected": Tag(L.s("m9.mcp.connected"), tone: .status(.done))
        case "failed": Tag(L.s("m9.mcp.failed"), tone: .status(.error))
        case "needsAuth", "needs-auth": Tag(L.s("m9.mcp.needsAuth"), tone: .status(.waiting))
        case "pending": Tag(L.s("m9.mcp.pending"), tone: .status(.waiting))
        default: Tag(L.s("m9.mcp.unknown"))
        }
    }
}
