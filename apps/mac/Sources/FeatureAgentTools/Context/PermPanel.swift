import SwiftUI
import OrreryUI

struct PermPanel: View {
    @Bindable var model: PermModel

    var body: some View {
        VStack(spacing: 0) {
            ToolScroll {
                if let f = model.fail { ToolFailure(fail: f) }
                if let n = model.added { InlineNote(L.f("m9.perm.written", n), tone: .status(.done), icon: .check) }
                ToolLoad(state: model.data, retry: { Task { await model.load() } }) { content($0) }
            }
            if model.data.value != nil { footer }
        }
    }

    @ViewBuilder private func content(_ d: PermData) -> some View {
        ToolHeading(L.s("m9.perm.suggested"))
        ToolHint(L.s("m9.perm.suggestedHint"))
        if model.advice.isEmpty { ToolHint(L.s("m9.perm.none")) }
        ForEach(model.advice) { a in
            ToolRow(title: a.rule.map(AgentMask.mask) ?? L.f("m9.perm.noRule", a.tool), detail: L.f("m9.perm.asked", a.tool, a.count), mono: true) {
                if a.risky { Tag(L.s("m9.perm.risky"), tone: .status(.error)) }
                if let c = a.covered { Tag(L.s("m9.perm.covered.\(c.rawValue)"), tone: c == .denied ? .status(.error) : .status(.done)) }
                if a.tickable, let r = a.rule { breadthTag(r) }
            } trailing: {
                if a.tickable { pick(a.id, label: a.rule.map(AgentMask.mask) ?? a.tool) }
            }
        }
        ForEach(model.custom, id: \.self) { rule in
            ToolRow(title: AgentMask.mask(rule), detail: L.s("m9.perm.mine"), mono: true) {
                breadthTag(rule)
            } trailing: {
                pick(rule, label: rule)
            }
        }
        HStack(spacing: Space.md) {
            KitTextField(L.s("m9.perm.custom"), text: $model.input, onSubmit: { model.addCustom() })
            KitButton(L.s("m9.perm.add"), icon: .plus, disabled: model.input.isEmpty) { model.addCustom() }
        }
        if let key = model.inputError { InlineNote(L.s(key), tone: .status(.error), icon: .toolFailed) }
        existing(L.s("m9.perm.sharedFile"), d.shared)
        existing(L.s("m9.perm.localFile"), d.local)
    }

    @ViewBuilder private func existing(_ title: String, _ set: PermRuleSet) -> some View {
        ToolHeading(title)
        if set.state == "unreadable" { InlineNote(L.s("m9.err.unreadable"), tone: .status(.error), icon: .toolFailed) }
        if set.allow.isEmpty && set.deny.isEmpty && set.state != "unreadable" { ToolHint(L.s("m9.perm.noRules")) }
        ForEach(Array(set.allow.enumerated()), id: \.offset) { _, rule in
            ToolRow(title: AgentMask.mask(rule), mono: true) {
                Tag(L.s("m9.perm.allow"), tone: .status(.done))
                breadthTag(rule)
            } trailing: { EmptyView() }
        }
        ForEach(Array(set.deny.enumerated()), id: \.offset) { _, rule in
            ToolRow(title: AgentMask.mask(rule), mono: true) {
                Tag(L.s("m9.perm.deny"), tone: .status(.error))
            } trailing: { EmptyView() }
        }
    }

    @ViewBuilder private func breadthTag(_ rule: String) -> some View {
        switch PermRules.breadth(rule) {
        case .wide: Tag(L.s("m9.perm.wide"), tone: .status(.error))
        case .prefix: Tag(L.s("m9.perm.prefix"), tone: .status(.waiting))
        case .narrow: EmptyView()
        }
    }

    private func pick(_ id: String, label: String) -> some View {
        let on = model.picked.contains(id)
        return IconButton(on ? .checkOn : .checkOff, label: label, size: .sm) { model.toggle(id) }
            .accessibilityAddTraits(on ? .isSelected : [])
    }

    private var footer: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            ToolHint(L.f("m9.perm.target", model.file))
            ForEach(model.chosen.filter { PermRules.breadth($0) == .wide }, id: \.self) { rule in
                InlineNote(L.f("m9.perm.wideWarn", AgentMask.mask(rule)), tone: .status(.error), icon: .toolFailed)
            }
            HStack(spacing: Space.md) {
                Spacer(minLength: 0)
                KitButton(L.f("m9.perm.apply", model.chosen.count), variant: .primary, disabled: model.chosen.isEmpty || model.writing) { Task { await model.apply() } }
            }
        }
        .padding(.horizontal, Space.x3)
        .padding(.vertical, Space.md)
        .hairline(.top)
    }
}
