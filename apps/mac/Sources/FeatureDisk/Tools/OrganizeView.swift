import SwiftUI
import OrreryBridge
import OrreryUI

struct OrganizeView: View {
    @Bindable var model: OrganizeModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            Segmented(OrgSection.allCases.map { ($0, L.s("m7.org.section.\($0.rawValue)")) }, selection: $model.section, label: L.s("m7.org.title"))
            ToolNoticeView(notice: model.notice)
            issues
            content
        }
        .task { await model.open() }
    }

    @ViewBuilder private var issues: some View {
        ForEach(Array(model.issues.prefix(FailureList.limit).enumerated()), id: \.offset) { _, issue in
            ToolRow(issue.name, status: (.error, OrgSpec.issueText(issue.reason)))
        }
        if model.issues.count > FailureList.limit { KitText(L.f("m6.more", model.issues.count - FailureList.limit), .caption, tone: .tertiary) }
    }

    @ViewBuilder private var content: some View {
        switch model.state {
        case .ready(let s):
            switch model.section {
            case .sources: OrganizeSources(model: model, state: s)
            case .rules: OrganizeRules(model: model)
            case .plan: OrganizePlanList(model: model)
            case .runs: OrganizeRunList(model: model, state: s)
            case .junk: OrganizeJunkList(model: model)
            }
        case .failed(let e):
            ToolFailure(error: e) { Task { await model.load() } }
        default:
            ShimmerRows(count: 6)
        }
    }
}

struct OrganizeConfirm: View {
    let model: OrganizeModel

    @ViewBuilder var body: some View {
        switch model.pending {
        case .run:
            if let p = model.plan.value {
                let kept = p.kept(model.excluded)
                card(
                    L.s("m7.org.confirmTitle"), L.f("m7.org.runBody", "\(kept.count)", DiskFormat.size(kept.reduce(0) { $0 + $1.size }), p.source),
                    L.s("m7.org.confirmOk"), preview: [p.source]
                )
            }
        case .undo(let id):
            if let r = model.state.value?.runs.first(where: { $0.id == id }) {
                card(L.s("m7.org.undoTitle"), L.f("m7.org.undoBody", "\(Int(r.moved))", DiskFormat.size(r.bytes), r.source), L.s("m7.org.undo"), preview: [r.source])
            }
        case .auto(let sources, _, _, _):
            card(L.s("m7.org.autoTitle"), L.s("m7.org.autoFolders"), L.s("m7.org.autoOn"), preview: sources)
        case nil: EmptyView()
        }
    }

    private func card(_ title: String, _ message: String, _ ok: String, preview: [String] = []) -> some View {
        ConfirmCard(
            .folder, title: title, message: message, preview: preview, confirmTitle: ok, destructive: false,
            confirm: { Task { await model.confirmPending() } }, cancel: { model.cancelPending() }
        )
    }
}

struct OrganizeSources: View {
    let model: OrganizeModel
    let state: OrgState

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            KitText(L.f("m7.org.sourcesHint", L.s(state.mode == "month" ? "m7.org.modeMonth" : "m7.org.modeType")), .caption, tone: .tertiary, lines: 3)
            if state.sources.isEmpty { EmptyState(.folder, title: L.s("m7.org.emptyTitle"), message: L.s("m7.org.noSource")) }
            ForEach(state.sources) { src in row(src) }
            adders
            Segmented(
                OrgSpec.modes.map { ($0, L.s($0 == "month" ? "m7.org.byMonth" : "m7.org.byType")) },
                selection: Binding(get: { state.mode }, set: { setMode($0) }), label: L.s("m7.org.mode")
            )
            if state.mode == "type" { kinds }
            HStack(spacing: Space.md) {
                KitIcon(state.auto ? .done : .stop, tone: state.auto ? .status(.done) : .tertiary)
                KitText(L.s(state.auto ? "m7.org.autoIsOn" : "m7.org.autoBody"), .small, tone: .secondary, lines: 3).frame(maxWidth: .infinity, alignment: .leading)
                KitButton(L.s(state.auto ? "m7.org.autoOff" : "m7.org.autoOn"), disabled: model.busy) { Task { await model.toggleAuto() } }
            }
            KitButton(L.s("m7.org.preview"), icon: .list, variant: .primary, disabled: model.busy || !state.sources.contains { $0.path == state.source && $0.ok }) {
                Task { await model.preview() }
            }
        }
    }

    private func setMode(_ mode: String) {
        Task { await model.patch(["mode": .string(mode)]) }
    }

    private func row(_ src: OrgSource) -> some View {
        let current = src.path == state.source
        let status: (SessionStatus, String) =
            !src.ok ? (.error, L.f("m7.org.sourceBad", OrgSpec.errorText(src.reason ?? "")))
            : current ? (.working, L.s("m7.org.current")) : (.idle, L.s("m7.org.available"))
        return ToolRow(src.path, status: status, actions: {
            KitButton(L.s("m7.org.use"), variant: .ghost, disabled: model.busy || !src.ok || current) { Task { await model.patch(["source": .string(src.path)]) } }
            KitButton(L.s("m7.org.removeSource"), icon: .close, variant: .ghost, disabled: model.busy) { Task { await model.removeSource(src.path) } }
        })
    }

    private var adders: some View {
        HStack(spacing: Space.md) {
            ForEach(["downloads", "desktop", "pick"], id: \.self) { kind in
                if kind == "pick" || !state.sources.contains(where: { $0.label == kind }) {
                    KitButton(L.s("m7.org.add.\(kind)"), icon: .plus, disabled: model.busy) { Task { await model.addSource(kind) } }
                }
            }
        }
    }

    private var kinds: some View {
        FlowRow(spacing: Space.xs) {
            ForEach(OrgSpec.kinds, id: \.self) { kind in
                let on = state.kinds.contains(kind)
                KitButton(L.s("m7.org.kind.\(kind)"), icon: on ? .check : nil, variant: on ? .secondary : .ghost, disabled: model.busy) {
                    Task { await model.patch(["kinds": ToolParse.strings(OrgSpec.toggleKind(state.kinds, kind))]) }
                }
                .accessibilityAddTraits(on ? .isSelected : [])
            }
        }
    }
}
