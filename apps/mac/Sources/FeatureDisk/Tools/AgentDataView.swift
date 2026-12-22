import SwiftUI
import OrreryBridge
import OrreryUI

struct AgentDataView: View {
    @Bindable var model: AgentDataModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            HStack(spacing: Space.md) {
                KitText(L.s("m7.agent.olderThan"), .caption, tone: .tertiary, lines: 2).frame(maxWidth: .infinity, alignment: .leading)
                Segmented(
                    AgentText.ages.map { ($0, $0 == 0 ? L.s("m7.agent.anyAge") : L.f("m7.agent.days", "\($0)")) }, selection: $model.age, label: L.s("m7.agent.ageLabel")
                )
                KitButton(L.s("m7.agent.scan"), icon: .refresh, disabled: model.running != nil) { Task { await model.refresh() } }
            }
            activity
            ToolNoticeView(notice: model.notice)
            ForEach(Array(model.procs.enumerated()), id: \.offset) { _, proc in
                ToolRow(proc, status: (.working, L.s("m7.agent.stillRunning")))
            }
            if case .failed(let e) = model.roots { ToolFailure(error: e) { Task { await model.refresh() } } }
            content
        }
        .task { await model.open() }
    }

    @ViewBuilder private var activity: some View {
        if model.busy {
            let label = AgentText.phase(model.progress.map { $0.phase ?? $0.op } ?? model.running?.progressOp ?? model.state.value?.busy ?? "")
            VStack(alignment: .leading, spacing: Space.xs) {
                HStack(spacing: Space.sm) {
                    KitIcon(.working, size: .sm, tone: .status(.working))
                    KitText(label, .small, tone: .status(.working))
                    if let p = model.progress {
                        KitText(p.total.map { L.f("m7.agent.of", DiskFormat.size(p.bytes), DiskFormat.size($0)) } ?? DiskFormat.size(p.bytes), .caption, tone: .tertiary)
                    }
                    Spacer(minLength: 0)
                    KitButton(L.s(model.stopping ? "m7.agent.stopping" : "m7.agent.cancel"), icon: .stop, disabled: model.stopping) { Task { await model.cancel() } }
                }
                if let f = model.progress?.fraction { ProgressView(value: f).accessibilityLabel(label) }
            }
        }
    }

    @ViewBuilder private var content: some View {
        switch model.state {
        case .ready(let s):
            if s.places.isEmpty {
                EmptyState(.disk, title: L.s("m7.agent.emptyTitle"), message: L.s("m7.agent.emptyBody"))
            } else {
                ForEach(s.recovered, id: \.self) { agent in
                    InlineNote(L.f("m7.agent.recovered", AgentText.name(agent)), tone: .status(.waiting), icon: .waiting)
                }
                ForEach(s.places) { place in AgentPlaceCard(model: model, place: place) }
                if let path = s.claudeApp {
                    ToolRow(
                        AgentText.name("claudeApp"), subtitle: path, meta: model.root("claudeApp").map { DiskFormat.size($0.bytes) },
                        status: (.idle, L.s("m7.agent.viewOnly"))
                    )
                }
            }
        case .failed(let e):
            ToolFailure(error: e) { Task { await model.refresh() } }
        default:
            ShimmerRows(count: 8)
        }
    }
}

struct AgentPlaceCard: View {
    @Bindable var model: AgentDataModel
    let place: AgentPlaceData

    var body: some View {
        Card(spacing: Space.sm) {
            header
            KitText(place.root, .monoSmall, tone: .tertiary, truncation: .middle).help(place.root)
            groups
            moveSection
            stripSection
        }
    }

    private var header: some View {
        let standing = place.standing
        let status: SessionStatus =
            switch standing {
            case .missing: .unknown
            case .inPlace, .linked: .idle
            case .moved: .done
            case .interrupted: .waiting
            case .unfinished: .working
            }
        return HStack(spacing: Space.sm) {
            KitText(AgentText.name(place.agent), .bodyStrong)
            HStack(spacing: Space.xxs) {
                StatusIcon(status, size: .sm)
                KitText(L.s("m7.agent.standing.\(standing.rawValue)"), .caption, tone: .status(status))
            }
            .accessibilityElement(children: .combine)
            Spacer(minLength: 0)
            if let r = model.root(place.agent), r.exists {
                KitText(L.f("m7.agent.total", DiskFormat.size(r.bytes), "\(Int(r.files))"), .caption, tone: .secondary)
            }
        }
    }

    @ViewBuilder private var groups: some View {
        if model.roots.isLoading {
            ShimmerRows(count: 3)
        } else if let r = model.root(place.agent) {
            ForEach(r.groups) { g in row(g) }
            if place.allows(.clean) && r.groups.contains(where: \.cleanable) {
                let count = model.pickedGroups(place.agent).count
                HStack(spacing: Space.md) {
                    KitText(L.f("m6.selected", count, DiskFormat.size(model.pickedBytes(place.agent))), .small, tone: .secondary)
                    Spacer(minLength: 0)
                    action(.clean, L.f("m7.agent.clean", "\(count)"), variant: .danger)
                }
            }
        }
    }

    private func row(_ g: AgentGroup) -> some View {
        let pickable = g.cleanable && place.allows(.clean)
        var sub = [AgentText.kind(g.kind), L.f("m7.agent.files", "\(Int(g.files))")]
        if g.idleOnly { sub.append(L.s("m7.agent.idleOnly")) }
        return ToolRow(
            AgentText.group(g.id), subtitle: sub.joined(separator: ", "), meta: DiskFormat.size(g.bytes),
            checked: pickable ? model.isPicked(place.agent, g.id) : nil, enabled: !model.busy, toggle: { model.toggle(place.agent, g.id) }
        )
    }

    @ViewBuilder private var moveSection: some View {
        switch place.standing {
        case .moved:
            if let m = place.moved {
                note(L.f("m7.agent.movedTo", m.target))
                note(m.originalDeleted ? L.s("m7.agent.originalDeleted") : L.f("m7.agent.original", m.backup))
                HStack(spacing: Space.md) {
                    action(.undo, L.s("m7.agent.undo"))
                    if !m.originalDeleted { action(.delete, L.s("m7.agent.deleteOriginal"), variant: .danger) }
                }
            }
        case .interrupted:
            InlineNote(L.f("m7.agent.interrupted", place.moved?.target ?? ""), tone: .status(.waiting), icon: .waiting)
            action(.discard, L.s("m7.agent.discard"), variant: .danger)
        case .linked:
            note(L.f("m7.agent.linkedByHand", place.linkTarget ?? ""))
        case .inPlace:
            HStack(spacing: Space.md) {
                action(.move, L.s("m7.agent.move"))
                note(L.s("m7.agent.moveHint"))
            }
        case .missing, .unfinished: EmptyView()
        }
    }

    @ViewBuilder private var stripSection: some View {
        if place.allows(.strip) {
            note(L.s("m7.agent.stripHint"))
            HStack(spacing: Space.md) {
                Segmented(AgentText.stripAges.map { ($0, L.f("m7.agent.days", "\($0)")) }, selection: $model.stripDays, label: L.s("m7.agent.stripLabel"))
                action(.strip, L.s("m7.agent.stripRun"))
            }
        }
    }

    private func note(_ text: String) -> some View {
        KitText(text, .caption, tone: .tertiary, lines: 3, truncation: .middle).help(text)
    }

    private func action(_ op: AgentOp, _ title: String, variant: ButtonVariant = .secondary) -> some View {
        KitButton(title, variant: variant, disabled: !model.can(op, place.agent)) { Task { await model.act(op, place.agent) } }
    }
}
