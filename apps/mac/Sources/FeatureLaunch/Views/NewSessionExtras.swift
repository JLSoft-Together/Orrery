import SwiftUI
import OrreryBridge
import OrreryUI

extension NewSessionSheet {
    @ViewBuilder var soonBanner: some View {
        if let soon = model.soon {
            Banner(.waiting, title: L.f("launch.soon.title", L.s("launch.agent.\(soon.provider.rawValue)"), soon.minutes), tone: .status(.waiting)) {
                KitText(L.s("launch.soon.message"), .small, tone: .secondary)
            } actions: {
                EmptyView()
            }
            .kitID("launch", "soon")
        }
    }

    @ViewBuilder var accountGroup: some View {
        if model.showAccounts {
            FieldGroup(L.s("launch.account")) {
                VStack(alignment: .leading, spacing: Space.xs) {
                    FlowRow(spacing: Space.sm) {
                        ForEach(model.accountChoices) { a in
                            FilterChip(a.label, icon: .account, selected: model.accountNow == a.id) { model.setAccount(a.id) }
                                .kitID("launch", "account-\(a.id)")
                        }
                    }
                    KitText(L.s("launch.account.note"), .small, tone: .tertiary, lines: 2)
                }
            }
        }
    }

    @ViewBuilder var recentGroup: some View {
        let recent = model.recent
        if !recent.isEmpty {
            FieldGroup(L.s("launch.recent")) {
                VStack(spacing: Space.xxs) {
                    ForEach(recent) { p in recentRow(p, last: recent.first { !model.isPinned($0.path) }?.id) }
                }
            }
        }
    }

    private func recentRow(_ p: LaunchProject, last: String?) -> some View {
        let pinned = model.isPinned(p.path)
        return HStack(spacing: Space.xs) {
            Button { model.projectPath = p.path } label: {
                HStack(spacing: Space.sm) {
                    KitIcon(.folder, size: .sm, tone: .tertiary)
                    KitText(p.name, .small, tone: model.projectPath == p.path ? .primary : .secondary)
                    if p.id == last { Tag(L.s("launch.recent.last")) }
                    KitText(p.path, .monoSmall, tone: .tertiary, truncation: .middle)
                    Spacer(minLength: 0)
                    if model.projectPath == p.path { KitIcon(.done, size: .sm, tone: .accent) }
                }
                .frame(height: Dim.Launch.recentRow)
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .focusEffectDisabled()
            .kitFocusable(outline: KitShape.control) { model.projectPath = p.path }
            .accessibilityLabel(p.name)
            .accessibilityAddTraits(model.projectPath == p.path ? [.isButton, .isSelected] : .isButton)
            .kitID("launch", "recent-\(p.id)")
            IconButton(.pin, label: L.s(pinned ? "launch.recent.unpin" : "launch.recent.pin"), size: .xs, id: "launch-pin-\(p.id)") { model.togglePin(p.path) }
                .accessibilityValue(L.s(pinned ? "launch.recent.pinned" : "launch.recent.unpinned"))
                .opacity(pinned ? 1 : 0.6)
        }
    }

    @ViewBuilder var templatesGroup: some View {
        if model.agent != .shell {
            FieldGroup(L.s("launch.templates")) {
                LazyVGrid(columns: [GridItem(.adaptive(minimum: Dim.Launch.chipMin), spacing: Space.sm, alignment: .leading)], alignment: .leading, spacing: Space.sm) {
                    ForEach(model.agentTemplates) { t in
                        HStack(spacing: Space.xxs) {
                            KitButton(t.name, variant: model.selectedTemplateId == t.id ? .primary : .secondary, size: .xs, id: "launch-template-\(t.id)") {
                                model.toggleTemplate(t)
                            }
                            if model.selectedTemplateId == t.id {
                                IconButton(.rename, label: L.s("launch.template.edit"), size: .xs, id: "launch-template-edit") { model.edit(t) }
                            }
                        }
                    }
                    KitButton(L.s("launch.template.new"), icon: .plus, variant: .ghost, size: .xs, disabled: model.templates.isFull, id: "launch-template-new") {
                        model.newDraft()
                    }
                }
                if let t = model.selectedTemplate {
                    KitText(t.preview, .monoSmall, tone: .tertiary, truncation: .middle)
                }
            }
        }
    }
}

struct LaunchTemplateForm: View {
    @Bindable var model: NewSessionModel

    var body: some View {
        if let draft = model.draft {
            DialogCard(.model, title: L.s(model.templates.list.contains { $0.id == draft.id } ? "launch.template.edit" : "launch.template.new"), dismiss: { model.draft = nil }, size: .md) {
                FieldGroup(L.s("launch.template.name")) {
                    KitTextField(L.s("launch.template.name.placeholder"), text: field(\.name), autoFocus: true, id: "template-name")
                }
                FieldGroup(L.s("launch.model")) {
                    Segmented(choices(LaunchAgent(rawValue: draft.agent)?.models.compactMap(\.cliName) ?? []), selection: field(\.model), id: "template-model")
                }
                FieldGroup(L.s("launch.template.permission")) {
                    Segmented(choices(draft.permissionOptions), selection: field(\.permissionMode), id: "template-permission")
                }
                if !draft.effortOptions.isEmpty {
                    FieldGroup(L.s("launch.template.effort")) {
                        Segmented(choices(draft.effortOptions), selection: field(\.effort), id: "template-effort")
                    }
                }
                if !draft.isValid {
                    KitText(L.s("launch.template.invalid"), .small, tone: .status(.error))
                }
            } footer: {
                if model.templates.list.contains(where: { $0.id == draft.id }) {
                    KitButton(L.s("launch.template.delete"), variant: .danger, id: "template-delete") { model.deleteDraft() }
                }
                Spacer(minLength: 0)
                KitButton(L.s("launch.cancel"), key: .cancel) { model.draft = nil }
                KitButton(L.s("launch.template.save"), variant: .primary, disabled: !draft.isValid, key: .confirm, id: "template-save") { model.saveDraft() }
            }
        }
    }

    private func choices(_ values: [String]) -> [(String?, String)] {
        [(nil, L.s("launch.template.default"))] + values.map { ($0, $0) }
    }

    private func field<T>(_ path: WritableKeyPath<LaunchTemplateDraft, T>) -> Binding<T> {
        Binding(get: { model.draft?[keyPath: path] ?? LaunchTemplateDraft(agent: model.agent)[keyPath: path] }, set: { model.draft?[keyPath: path] = $0 })
    }
}
