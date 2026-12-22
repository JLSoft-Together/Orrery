import SwiftUI
import OrreryBridge
import OrreryUI

struct MoveView: View {
    let model: MoveModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            KitText(L.s("m6.move.hint"), .caption, tone: .tertiary, lines: 2)
            HStack(spacing: Space.md) {
                KitButton(L.s("m6.move.pick"), icon: .folder, disabled: model.running) { Task { await model.pick() } }
                KitButton(L.s("disk.reload"), icon: .refresh, variant: .ghost, disabled: model.running) { Task { await model.load() } }
            }
            if model.running { running }
            ToolNoticeView(notice: model.notice)
            if let p = model.plan { planCard(p) }
            candidates
            volumes
            history
        }
        .task { await model.load() }
    }

    @ViewBuilder private var running: some View {
        let p = model.progress
        Banner(.working, title: p.map { L.f("m6.move.phase", Self.phase($0.phase)) } ?? L.s("m6.move.starting"), tone: .status(.working)) {
            if let p, p.total > 0 {
                ProgressBar(fraction: p.bytes / p.total)
                KitText(L.f("m6.move.copied", DiskFormat.size(p.bytes), DiskFormat.size(p.total)), .caption, tone: .tertiary)
            }
        } actions: {
            KitButton(L.s("m6.cancel"), icon: .stop) { Task { await model.cancel() } }
        }
    }

    private func planCard(_ p: MovePlan) -> some View {
        Card(spacing: Space.sm) {
            KitText(L.f("m6.move.from", p.source), .small, truncation: .middle).help(p.source)
            KitText(L.f("m6.move.to", p.target), .small, truncation: .middle).help(p.target)
            KitText(L.f("m6.move.sizes", DiskFormat.size(p.bytes), DiskFormat.size(p.need), DiskFormat.size(p.free)), .caption, tone: .secondary)
            KitButton(L.s("m6.move.run"), variant: .primary, disabled: model.running) { Task { await model.run() } }
        }
    }

    @ViewBuilder private var candidates: some View {
        switch model.candidates {
        case .ready(let list) where list.isEmpty:
            EmptyState(.disk, title: L.s("m6.move.empty"), message: L.s("m6.move.emptyBody"))
        case .ready(let list):
            LazyVStack(alignment: .leading, spacing: 0) {
                ForEach(list) { c in
                    let status: (SessionStatus, String)? = c.guide ? (.waiting, L.s("m6.move.guide")) : c.block.map { (.waiting, DiskReason.text($0)) }
                    ToolRow(c.path, subtitle: c.kind, meta: c.size.map(DiskFormat.size), status: status) {
                        KitButton(L.s("m6.move.choose"), variant: model.chosen == c.id ? .primary : .secondary, disabled: c.guide || c.block != nil || model.running) {
                            Task { await model.choose(c) }
                        }
                    }
                }
            }
        case .failed(let e):
            ToolFailure(error: e) { Task { await model.load() } }
        default:
            ShimmerRows(count: 4)
        }
    }

    @ViewBuilder private var volumes: some View {
        switch model.volumes {
        case .ready(let list):
            KitText(L.s("m6.move.volumes"), .smallStrong)
            ForEach(list) { v in
                ToolRow(
                    v.label.isEmpty ? v.mount : "\(v.label) (\(v.mount))", meta: L.f("disk.free", DiskFormat.size(v.free), DiskFormat.size(v.total)), help: v.mount,
                    status: v.reason.map { (.error, DiskReason.text($0)) }
                ) {
                    KitButton(L.s("m6.move.here"), disabled: v.reason != nil || model.planning || model.running) { Task { await model.makePlan(v) } }
                }
            }
            if model.planning { ShimmerRows(count: 1) }
        case .loading:
            ShimmerRows(count: 2)
        case .failed(let e):
            ToolFailure(error: e)
        case .idle:
            EmptyView()
        }
    }

    @ViewBuilder private var history: some View {
        switch model.state {
        case .ready(let s):
            if !s.pending.isEmpty {
                KitText(L.s("m6.move.pending"), .smallStrong)
                ForEach(s.pending) { p in
                    ToolRow(p.source, subtitle: p.target, help: "\(p.source)\n\(p.target)", status: (.waiting, L.s("m6.move.interrupted"))) {
                        ForEach(p.actions, id: \.self) { a in
                            KitButton(L.s("m6.move.action.\(a)"), disabled: model.running) { Task { await model.recover(p, action: a) } }
                        }
                    }
                }
            }
            if !s.moves.isEmpty {
                KitText(L.s("m6.move.history"), .smallStrong)
                ForEach(s.moves) { m in
                    ToolRow(
                        m.source, subtitle: m.leftover.map { "\(m.target), \(L.f("m6.move.leftover", $0))" } ?? m.target, meta: DiskFormat.size(m.bytes),
                        help: "\(m.source)\n\(m.target)", status: m.back ? (.done, L.s("m6.move.returned")) : nil
                    ) {
                        KitButton(L.s("m6.move.back"), disabled: m.back || model.running) { Task { await model.back(m) } }
                    }
                }
            }
        case .failed(let e):
            ToolFailure(error: e) { Task { await model.load() } }
        default:
            ShimmerRows(count: 2)
        }
    }

    static func phase(_ p: String) -> String {
        ["copy", "verify", "switch", "cleanup", "done", "rollback"].contains(p) ? L.s("m6.move.phase.\(p)") : p
    }
}
