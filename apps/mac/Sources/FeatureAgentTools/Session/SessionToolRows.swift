import SwiftUI
import OrreryUI

struct ExtensionGroup: Equatable, Identifiable {
    let kind: String
    let items: [ProjectExtension]

    var id: String { kind }
    var titleKey: String { kind == "mcp" ? "m9.session.group.mcp" : "m9.session.group.plugin" }

    static func of(_ items: [ProjectExtension]) -> [ExtensionGroup] {
        ["mcp", "plugin"].compactMap { kind in
            let own = items.filter { $0.kind == kind }
            return own.isEmpty ? nil : ExtensionGroup(kind: kind, items: own)
        }
    }

    func onCount(_ wanted: (ProjectExtension) -> Bool) -> Int { items.filter(wanted).count }
}

struct SessionToolGroup: View {
    let group: ExtensionGroup
    let model: SessionToolsModel

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: Space.sm) {
                ToolHeading(L.s(group.titleKey))
                KitText(L.f("m9.session.onCount", group.onCount { model.wanted($0) }, group.items.count), .small, tone: .tertiary)
            }
            .padding(.bottom, Space.xs)
            .hairline(.bottom)
            ForEach(group.items) { SessionToolRow(item: $0, model: model) }
        }
    }
}

struct SessionToolRow: View {
    let item: ProjectExtension
    let model: SessionToolsModel

    var body: some View {
        HStack(spacing: Space.md) {
            KitText(item.name, .mono, truncation: .middle)
            if !item.scope.isEmpty { KitText(item.scope, .small, tone: .tertiary) }
            Spacer(minLength: Space.sm)
            if model.wanted(item) != item.enabled { Tag(L.s("m9.session.draft"), tone: .status(.waiting)) }
            if item.kind == "mcp", let u = model.usage?.value {
                KitText(L.f("m9.session.uses", u.uses(item.name)), .small, tone: model.unused(item) ? .status(.waiting) : .tertiary)
            }
            if item.locked {
                KitText(L.s("m9.session.locked"), .small, tone: .tertiary)
            } else {
                KitSwitch(item.name, id: "project-\(item.id)", compact: true, isOn: Binding(get: { model.wanted(item) }, set: { _ in model.toggle(item) }))
                    .disabled(model.applying)
            }
        }
        .padding(.vertical, Space.sm)
        .hairline(.bottom)
        .accessibilityElement(children: .contain)
    }
}
