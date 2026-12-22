import SwiftUI
import OrreryBridge
import OrreryUI

struct OrganizeRules: View {
    let model: OrganizeModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            KitText(L.s("m7.org.rules.hint"), .caption, tone: .tertiary, lines: 2)
            ForEach(Array(model.drafts.enumerated()), id: \.offset) { i, rule in
                HStack(spacing: Space.sm) {
                    Segmented(OrgSpec.ruleKinds.map { ($0, L.s("m7.org.rules.\($0)")) }, selection: field(i, \.kind), label: L.s("m7.org.rules.kind"))
                    KitTextField(L.s("m7.org.rules.value"), text: field(i, \.value))
                    KitTextField(L.s("m7.org.rules.folder"), text: field(i, \.folder))
                    IconButton(.close, label: L.s("m7.org.rules.remove")) { model.removeRule(i) }
                }
                .disabled(model.busy)
                .accessibilityLabel(rule.folder)
            }
            HStack(spacing: Space.md) {
                KitButton(L.s("m7.org.rules.add"), icon: .plus, disabled: model.busy || model.drafts.count >= OrgSpec.maxRules) { model.addRule() }
                KitButton(L.s("m7.org.rules.save"), icon: .check, variant: .primary, disabled: model.busy || !model.rulesValid || !model.rulesDirty) {
                    Task { await model.saveRules() }
                }
            }
            if !model.rulesValid { InlineNote(L.s("m7.org.rules.invalid"), tone: .status(.error), icon: .error) }
        }
    }

    private func field(_ index: Int, _ key: WritableKeyPath<OrgRule, String>) -> Binding<String> {
        Binding(
            get: { model.drafts.indices.contains(index) ? model.drafts[index][keyPath: key] : "" },
            set: { if model.drafts.indices.contains(index) { model.drafts[index][keyPath: key] = $0 } }
        )
    }
}

struct OrganizePlanList: View {
    let model: OrganizeModel

    var body: some View {
        switch model.plan {
        case .idle:
            EmptyState(.list, title: L.s("m7.org.noPlanTitle"), message: L.s("m7.org.noPlanBody")) {
                KitButton(L.s("m7.org.preview"), icon: .list, disabled: model.busy) { Task { await model.preview() } }
            }
        case .loading:
            KitText(L.s("m7.org.planLoading"), .caption, tone: .tertiary)
            ShimmerRows(count: 8)
        case .failed(let e):
            ToolFailure(error: e) { Task { await model.preview() } }
        case .ready(let p):
            list(p)
        }
    }

    @ViewBuilder private func list(_ p: OrgPlan) -> some View {
        if let e = p.error {
            InlineNote(OrgSpec.errorText(e), tone: .status(.error), icon: .error)
        } else if p.items.isEmpty {
            EmptyState(.done, title: L.s("m7.org.emptyPlanTitle"), message: L.s("m7.org.emptyPlanBody"))
        } else {
            let kept = p.kept(model.excluded)
            KitText(L.f("m7.org.planHint", "\(kept.count)", p.source, "\(p.skipped)"), .caption, tone: .tertiary, lines: 3)
            HStack(spacing: Space.md) {
                KitText(L.f("m7.org.planSize", DiskFormat.size(kept.reduce(0) { $0 + $1.size })), .small, tone: .secondary)
                Spacer(minLength: 0)
                KitButton(L.s("m7.org.rescan"), icon: .refresh, variant: .ghost, disabled: model.busy) { Task { await model.preview() } }
                KitButton(L.f("m7.org.run", "\(kept.count)"), icon: .check, variant: .primary, disabled: model.busy || kept.isEmpty) { model.askRun() }
            }
            LazyVStack(alignment: .leading, spacing: 0) {
                ForEach(p.items) { item in
                    let on = !model.excluded.contains(item.id)
                    ToolRow(
                        item.name, subtitle: L.f("m7.org.moveLine", item.folder, item.target), meta: DiskFormat.size(item.size),
                        checked: on, enabled: !model.busy, status: on ? nil : (.idle, L.s("m7.org.excluded")), toggle: { model.toggleItem(item.id) }
                    )
                }
            }
        }
    }
}

struct OrganizeRunList: View {
    let model: OrganizeModel
    let state: OrgState

    var body: some View {
        if state.runs.isEmpty {
            EmptyState(.history, title: L.s("m7.org.emptyRunsTitle"), message: L.s("m7.org.emptyRunsBody"))
        } else {
            KitText(L.s("m7.org.runsHint"), .caption, tone: .tertiary)
            LazyVStack(alignment: .leading, spacing: 0) {
                ForEach(state.runs) { run in row(run) }
            }
        }
    }

    private func row(_ r: OrgRun) -> some View {
        var sub = [Date(timeIntervalSince1970: r.at / 1000).formatted(.dateTime.day().month().year().hour().minute().locale(L.locale)), r.source]
        if r.auto { sub.append(L.s("m7.org.auto")) }
        return ToolRow(
            L.f("m7.org.runTitle", "\(Int(r.moved))", DiskFormat.size(r.bytes)), subtitle: sub.joined(separator: ", "),
            status: r.undone ? (.idle, L.s("m7.org.undone")) : (.done, L.s("m7.org.done")), actions: {
            KitButton(L.s("m7.org.undo"), icon: .undo, disabled: model.busy || r.undone) { model.askUndo(r.id) }
        })
    }
}

struct OrganizeJunkList: View {
    let model: OrganizeModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            KitText(L.s("m7.org.junk.hint"), .caption, tone: .tertiary, lines: 3)
            HStack(spacing: Space.md) {
                KitButton(L.s("m7.org.junk.scan"), icon: .search, disabled: model.busy || model.junk.isLoading) { Task { await model.scanJunk() } }
                KitButton(L.f("m7.org.junk.remove", "\(model.picks.count)"), icon: .trash, variant: .danger, disabled: model.busy || model.picks.isEmpty) {
                    Task { await model.removeJunk() }
                }
            }
            OutcomeView(outcome: model.outcome)
            results
        }
    }

    @ViewBuilder private var results: some View {
        switch model.junk {
        case .idle:
            EmptyState(.search, title: L.s("m7.org.section.junk"), message: L.s("m7.org.junk.idle"))
        case .loading:
            ShimmerRows(count: 8)
        case .failed(let e):
            ToolFailure(error: e) { Task { await model.scanJunk() } }
        case .ready(let j):
            if !j.indexed {
                EmptyState(.disk, title: L.s("m7.org.section.junk"), message: L.s("m7.org.junk.notIndexed"))
            } else if j.items.isEmpty {
                EmptyState(.done, title: L.s("m7.org.section.junk"), message: L.s("m7.org.junk.none"))
            } else {
                LazyVStack(alignment: .leading, spacing: 0) {
                    ForEach(j.items) { item in
                        ToolRow(
                            item.path, subtitle: item.target.map { L.f("m7.org.junk.target", $0) }, checked: model.picks.contains(item.path),
                            enabled: !model.busy, status: status(item.state), toggle: { model.toggleJunk(item.path) }
                        )
                    }
                }
                if j.truncated { InlineNote(L.s("m7.org.junk.truncated"), tone: .status(.waiting), icon: .waiting) }
            }
        }
    }

    private func status(_ state: String) -> (SessionStatus, String) {
        switch state {
        case "broken": (.error, L.s("m7.org.junk.broken"))
        case "unknown": (.unknown, L.s("m7.org.junk.unknown"))
        default: (.idle, L.s("m7.org.junk.empty"))
        }
    }
}
