import SwiftUI
import OrreryBridge
import OrreryUI

public struct NewSessionSheet: View {
    @Bindable var model: NewSessionModel
    let create: (LaunchRequest) -> Void
    let dismiss: () -> Void
    let quick: (LaunchQuickAction) -> Void

    public init(model: NewSessionModel, create: @escaping (LaunchRequest) -> Void, quick: @escaping (LaunchQuickAction) -> Void = { _ in }, dismiss: @escaping () -> Void) {
        self.model = model
        self.quick = quick
        self.create = create
        self.dismiss = dismiss
    }

    public var body: some View {
        if model.draft != nil {
            LaunchTemplateForm(model: model)
        } else {
            main
        }
    }

    private var main: some View {
        mainCard.task { await model.loadAccounts() }
    }

    private var mainCard: some View {
        DialogCard(.plus, title: L.s("launch.title"), dismiss: dismiss) {
            FieldGroup(L.s("launch.machine")) {
                VStack(spacing: Space.sm) {
                    ForEach(model.machines) { m in machineOption(m) }
                }
            }
            FieldGroup(L.s("launch.project")) {
                MenuField(
                    .folder, value: model.project?.name ?? L.s("launch.project.home"), hint: model.project?.path,
                    entries: model.projects.map { p in
                        MenuEntry(id: p.path, title: p.name, icon: .folder) { model.projectPath = p.path }
                    }
                )
            }
            recentGroup
            resumeGroup
            quickGroup
            worktreeGroup
            HStack(alignment: .top, spacing: Space.xl) {
                FieldGroup(L.s("launch.agent")) {
                    HStack(spacing: Space.sm) {
                        ForEach(LaunchAgent.allCases) { a in
                            OptionCard(L.s("launch.agent.\(a.rawValue)"), selected: model.agent == a, compact: true) {
                                model.agent = a
                            } leading: {
                                KitIcon(Icon.provider(a.provider), size: .md, tone: a.provider.tone)
                            } trailing: {
                                EmptyView()
                            }
                        }
                    }
                }
                .layoutPriority(1)
                FieldGroup(L.s("launch.model")) {
                    MenuField(
                        .model, value: Self.label(model.model), hint: model.models.isEmpty ? nil : Self.cycleKey.display,
                        entries: model.models.map { m in
                            MenuEntry(id: m.id, title: Self.label(m), icon: .model) { model.model = m }
                        }
                    )
                }
                .frame(minWidth: Dim.Launch.modelMin)
            }
            accountGroup
            templatesGroup
            soonBanner
            KeyAction(Self.cycleKey) { model.cycleModel() }
        } footer: {
            KitText(footerText, .small, tone: footerError ? .status(.error) : .tertiary, lines: 2)
                .frame(maxWidth: .infinity, alignment: .leading)
            KitButton(L.s("launch.cancel"), key: .cancel, action: dismiss)
            KitButton(L.s(model.creating ? "launch.creating" : "launch.create"), variant: .primary, shortcut: Shortcut("↩", []), disabled: !model.canCreate, key: .confirm) {
                submit()
            }
        }
    }

    private func submit() {
        Task {
            if let r = await model.prepare() { create(r) }
        }
    }

    private var footerError: Bool { blockText != nil || model.error != nil || model.worktreeProblem != nil }

    private var footerText: String {
        blockText ?? model.error ?? model.worktreeProblem.map { L.s($0) } ?? L.s("launch.hint")
    }

    private var worktreeGroup: some View {
        FieldGroup(L.s("launch.worktree")) {
            HStack(spacing: Space.md) {
                KitToggle(L.s("launch.worktree.new"), isOn: $model.worktree)
                KitText(L.s("launch.worktree.new"), .body)
                if model.worktree {
                    KitTextField(L.s("launch.worktree.placeholder"), text: $model.worktreeName, icon: .branch, autoFocus: true) { submit() }
                        .padding(.horizontal, Space.md)
                        .frame(height: Size.optionCompact)
                        .elevation(.hairline, surface: .surface, radius: Radius.control)
                }
            }
            if let path = model.worktreePath {
                KitText(L.f("launch.worktree.path", path), .monoSmall, tone: .tertiary, truncation: .middle)
            }
        }
    }

    static let cycleKey = Shortcut("m", .option)

    static func label(_ m: LaunchModel?) -> String {
        guard let m else { return L.s("launch.model.none") }
        return m.cliName ?? L.s("launch.model.default")
    }

    private var blockText: String? {
        model.block.map { L.s("launch.block.\($0.rawValue)") }
    }

    private func machineOption(_ m: LaunchMachine) -> some View {
        OptionCard(
            m.info.name, subtitle: subtitle(m), selected: model.machineId == m.id, disabled: !m.selectable
        ) {
            model.select(machine: m.id)
        } leading: {
            KitIcon(.hosts, size: .md, tone: .secondary)
        } trailing: {
            if m.info.isLocal {
                Tag(L.s("machine.tag.local"))
            } else if m.info.reach != .online {
                Tag(L.s(m.info.reach.labelKey))
            } else if let role = m.info.role {
                RoleBadge(role)
            }
        }
    }

    private func subtitle(_ m: LaunchMachine) -> String {
        if m.info.isLocal { return L.f("launch.sub.local", m.sessionCount) }
        if m.info.reach != .online {
            let ago = Format.age(m.info.lastSeen)
            return ago.isEmpty ? L.s(m.info.reach.labelKey) : L.f("launch.sub.offline", ago)
        }
        return L.f("launch.sub.remote", L.s("machine.link.\(m.info.link.rawValue)"), m.sessionCount)
    }
}
