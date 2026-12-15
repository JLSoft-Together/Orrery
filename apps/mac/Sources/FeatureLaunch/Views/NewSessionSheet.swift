import SwiftUI
import OrreryBridge
import OrreryUI

public struct NewSessionSheet: View {
    @Bindable var model: NewSessionModel
    let create: (LaunchRequest) -> Void
    let dismiss: () -> Void

    public init(model: NewSessionModel, create: @escaping (LaunchRequest) -> Void, dismiss: @escaping () -> Void) {
        self.model = model
        self.create = create
        self.dismiss = dismiss
    }

    public var body: some View {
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
        } footer: {
            KitText(blockText ?? L.s("launch.hint"), .small, tone: blockText == nil ? .tertiary : .status(.error), lines: 2)
                .frame(maxWidth: .infinity, alignment: .leading)
            KitButton(L.s("launch.cancel"), key: .cancel, action: dismiss)
            KitButton(L.s("launch.create"), variant: .primary, shortcut: Shortcut("↩", []), disabled: !model.canCreate, key: .confirm) {
                if let r = model.request() { create(r) }
            }
        }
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
