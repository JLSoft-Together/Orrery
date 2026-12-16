import SwiftUI
import OrreryBridge
import OrreryUI

enum DetailTab: Hashable {
    case timeline, files, activity
}

struct SessionDetailView: View {
    let detail: SessionDetail
    @Bindable var model: OrbitModel
    let actions: OrbitActions
    @State private var tab: DetailTab = .timeline

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            header
            Hairline()
            HStack {
                Segmented([
                    (DetailTab.timeline, L.f("orbit.detail.timeline", detail.lanes.count)),
                    (.files, L.f("orbit.detail.files", detail.files.count)),
                    (.activity, L.f("orbit.detail.activity", detail.events.count)),
                ], selection: $tab)
                Spacer(minLength: 0)
            }
            .padding(.horizontal, Space.xl)
            .padding(.vertical, Space.md)
            tabBody(tab).frame(maxHeight: .infinity, alignment: .top)
        }
        .kitSurface(.surface)
    }

    private var header: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            HStack(spacing: Space.sm) {
                KitIcon(Icon.provider(detail.provider), size: .md, tone: detail.provider.tone)
                if model.renaming == detail.ref {
                    InlineRenameField(L.s("orbit.rename.placeholder"), text: $model.rename.draft, commit: commitRename, cancel: { model.cancelRename() })
                } else {
                    KitText(detail.title, .title, truncation: .middle)
                        .onTapGesture { model.beginRename(detail.ref) }
                        .help(L.s("orbit.rename.hint"))
                    IconButton(.rename, label: L.s("orbit.action.rename"), size: .sm) { model.beginRename(detail.ref) }
                }
                Spacer(minLength: Space.xs)
                IconButton(.close, label: L.s("orbit.detail.close")) { model.select(nil) }
            }
            HStack(spacing: Space.sm) {
                StatusBadge(detail.status)
                if let d = detail.detail, !d.isEmpty { KitText(d, .small, tone: .secondary) }
                AgeText(detail.detailSince)
                ClockReader { now in
                    let since = Format.age(detail.since, now: now)
                    if !since.isEmpty { KitText(L.f("orbit.detail.since", since), .small, tone: .tertiary) }
                }
            }
            if let note = detail.note { InlineNote(note, icon: .comment) }
            CardSignalsView(detail: detail, actions: actions)
            FlowRow(spacing: Space.xs) {
                Tag(detail.machine)
                Tag(detail.project)
                if let b = detail.branch { Tag(b, mono: true) }
                if let m = detail.model { Tag(m, mono: true) }
                ClockReader { now in
                    let started = Format.age(detail.started, now: now)
                    if !started.isEmpty { Tag(L.f("orbit.detail.started", started)) }
                }
                if let pct = detail.contextPct { Tag(L.f("orbit.context", Int(pct.rounded())), tone: pct >= 90 ? .status(.error) : pct >= 70 ? .status(.waiting) : .tertiary) }
                if let d = detail.diff, d.files > 0 { Tag("\(d.files)  +\(d.insertions) -\(d.deletions)", tone: .status(.done), mono: true) }
            }
            FlowRow(spacing: Space.sm) {
                KitButton(L.s("orbit.action.open"), icon: .openPane, variant: .primary) { actions.open(detail.ref) }
                if detail.isLocal, let d = detail.diff, d.files > 0 {
                    KitButton(L.f("orbit.viewChanges", d.files), icon: .diff) { actions.viewChanges(detail.ref) }
                }
                KitButton(L.s(model.cards.first { $0.ref == detail.ref }?.pinned == true ? "orbit.action.unpin" : "orbit.action.pin"), icon: .pin, variant: .ghost) {
                    actions.togglePin(detail.ref)
                }
                if detail.isLocal { KitButton(L.s(detail.note == nil ? "note.add" : "note.edit"), icon: .comment, variant: .ghost) { actions.note(detail.ref) } }
                if detail.canStop { KitButton(L.s("orbit.action.stop"), icon: .stop, variant: .ghost) { actions.stop(detail.ref) } }
                if detail.ended { KitButton(L.s("orbit.action.dismiss"), icon: .close, variant: .ghost) { actions.dismiss(detail.ref) } }
            }
        }
        .padding(Space.xl)
    }

    @ViewBuilder private func tabBody(_ tab: DetailTab) -> some View {
        switch tab {
        case .timeline:
            if detail.lanes.isEmpty {
                EmptyState(.timeline, title: L.s("orbit.detail.noLanes"), message: L.s("orbit.detail.noLanes.message"))
            } else {
                KitList(detail.lanes) { LaneRow(lane: $0) }.padding(.horizontal, Space.md)
            }
        case .files:
            if detail.files.isEmpty {
                EmptyState(.file, title: L.s("orbit.detail.noFiles"), message: L.s("orbit.detail.noFiles.message"))
            } else {
                KitList(detail.files) { FileRow(file: $0) }.padding(.horizontal, Space.md)
            }
        case .activity:
            if detail.events.isEmpty {
                EmptyState(.tool, title: L.s("orbit.detail.noEvents"), message: L.s("orbit.detail.noEvents.message"))
            } else {
                KitList(detail.events) { EventRow(event: $0) }.padding(.horizontal, Space.md)
            }
        }
    }

    private func commitRename() {
        if let (ref, alias) = model.endRename() { actions.rename(ref, alias) }
    }
}

struct LaneRow: View {
    let lane: DetailLane

    var body: some View {
        VStack(alignment: .leading, spacing: Space.xxs) {
            HStack(spacing: Space.xs) {
                if lane.depth > 0 { Color.clear.frame(width: CGFloat(lane.depth) * Space.treeIndent) }
                StatusIcon(lane.status, size: .sm)
                KitText(lane.main ? L.s("orbit.lane.main") : lane.name, lane.main ? .smallStrong : .small, truncation: .middle)
                KitText(L.s(lane.status.labelKey), .caption, tone: .status(lane.status))
                Spacer(minLength: Space.xs)
                if let tool = lane.tool { Tag(tool, mono: true) }
                if let m = lane.model { Tag(m) }
                KitText(L.f("orbit.lane.calls", lane.calls), .caption, tone: .tertiary)
                KitText(lane.duration, .caption, tone: .tertiary)
            }
            TimelineTrack(lane.spec)
        }
        .padding(.horizontal, Space.md)
        .padding(.vertical, Space.xs)
        .accessibilityElement(children: .combine)
    }
}

struct FileRow: View {
    let file: DetailFile

    var body: some View {
        HStack(spacing: Space.sm) {
            KitIcon(file.access == .edit ? .edit : .read, size: .sm, tone: file.access == .edit ? .status(.working) : .tertiary)
            KitText(L.s(file.access == .edit ? "orbit.file.edit" : "orbit.file.read"), .caption, tone: file.access == .edit ? .status(.working) : .tertiary)
            KitText(file.name, .small)
            KitText(file.path, .caption, tone: .tertiary, truncation: .middle)
            Spacer(minLength: Space.xs)
            KitText(String(file.count), .caption, tone: .tertiary)
        }
        .padding(.horizontal, Space.md)
        .frame(height: Size.row)
        .help(file.path)
        .accessibilityElement(children: .combine)
    }
}

struct EventRow: View {
    let event: DetailEvent

    var body: some View {
        HStack(spacing: Space.sm) {
            KitText(event.clock, .monoSmall, tone: .tertiary)
            icon
            KitText(title, .small, tone: event.failed ? .status(.error) : .primary)
            if let a = event.agent { Tag(a) }
            if let t = event.text { KitText(t, .caption, tone: .tertiary, truncation: .middle) }
            Spacer(minLength: Space.xs)
            if event.failed { KitText(L.s("orbit.event.failed"), .caption, tone: .status(.error)) }
            if let d = event.duration { KitText(event.open ? L.f("orbit.event.running", d) : d, .caption, tone: event.open ? .status(.working) : .tertiary) }
        }
        .padding(.horizontal, Space.md)
        .frame(height: Size.row)
        .accessibilityElement(children: .combine)
    }

    @ViewBuilder private var icon: some View {
        switch event.kind {
        case .tool: KitIcon(event.failed ? .toolFailed : .tool, size: .sm, tone: event.failed ? .status(.error) : .secondary)
        case .agentStarted: KitIcon(.person, size: .sm, tone: .status(.working))
        case .agentDone: KitIcon(.done, size: .sm, tone: .status(.done))
        case .status: KitIcon(.waiting, size: .sm, tone: .status(.waiting))
        case .started: KitIcon(.terminal, size: .sm, tone: .secondary)
        case .other: KitIcon(.info, size: .sm, tone: .tertiary)
        }
    }

    private var title: String {
        switch event.kind {
        case .tool(let name): name.isEmpty ? L.s("orbit.event.tool") : name
        case .agentStarted: L.s("orbit.event.agentStarted")
        case .agentDone: L.s("orbit.event.agentDone")
        case .status: L.s("orbit.event.status")
        case .started: L.s("orbit.event.started")
        case .other(let k): k
        }
    }
}
