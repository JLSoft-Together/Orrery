import SwiftUI
import OrreryBridge
import OrreryUI

struct SnapView: View {
    let model: SnapModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            KitText(L.s("m6.snap.hint"), .caption, tone: .tertiary, lines: 2)
            schedule
            ToolNoticeView(notice: model.notice)
            if case .idle = model.compare { snapshots } else { compare }
        }
        .task { await model.load() }
    }

    private func choose(_ freq: String) {
        Task { await model.setFrequency(freq) }
    }

    @ViewBuilder private var schedule: some View {
        switch model.schedule {
        case .ready(let s):
            HStack(spacing: Space.md) {
                KitText(L.s("m6.snap.schedule"), .smallStrong)
                Segmented(
                    SnapModel.frequencies.map { ($0, L.s("m6.snap.freq.\($0)")) },
                    selection: Binding(get: { s.freq }, set: { choose($0) }),
                    label: L.s("m6.snap.schedule")
                )
                KitButton(L.s(s.telegram ? "m6.snap.telegramOn" : "m6.snap.telegramOff"), icon: s.telegram ? .bell : .snooze, disabled: model.saving) {
                    Task { await model.setTelegram(!s.telegram) }
                }
                Spacer(minLength: 0)
                if s.running {
                    KitText(L.s(s.paused ? "m6.snap.paused" : "m6.snap.running"), .caption, tone: .status(.working))
                } else if let at = s.lastAt {
                    KitText(L.f(s.lastOk ? "m6.snap.last" : "m6.snap.lastFailed", Self.when(at)), .caption, tone: s.lastOk ? .tertiary : .status(.error))
                }
            }
        case .failed(let e):
            ToolFailure(error: e) { Task { await model.load() } }
        default:
            ShimmerRows(count: 1)
        }
    }

    @ViewBuilder private var snapshots: some View {
        switch model.snaps {
        case .ready(let list) where list.isEmpty:
            EmptyState(.history, title: L.s("m6.snap.empty"), message: L.s("m6.snap.emptyBody"))
        case .ready(let list):
            LazyVStack(alignment: .leading, spacing: 0) {
                ForEach(list) { s in
                    ToolRow(Self.when(s.at), subtitle: s.roots.joined(separator: ", "), meta: DiskFormat.size(s.bytes), help: s.roots.joined(separator: "\n")) {
                        KitButton(L.s("m6.snap.compareNow")) { Task { await model.open(s.id) } }
                    }
                }
            }
        case .failed(let e):
            ToolFailure(error: e) { Task { await model.load() } }
        default:
            ShimmerRows(count: 4)
        }
    }

    @ViewBuilder private var compare: some View {
        KitButton(L.s("m6.back"), variant: .ghost) { model.closeCompare() }
        switch model.compare {
        case .ready(let c):
            if !c.path.isEmpty {
                KitText(c.path, .smallStrong, truncation: .middle).help(c.path)
                KitButton(L.s("disk.up"), icon: .up, variant: .ghost) {
                    let parent = DiskPath.parent(c.path) ?? ""
                    Task { await model.open(c.id, path: parent == "/" || !c.covered ? "" : parent) }
                }
            }
            if !c.covered { ToolNoticeView(notice: .warning(L.s("m6.snap.partial"))) }
            LazyVStack(alignment: .leading, spacing: 0) {
                if c.path.isEmpty && !c.top.isEmpty {
                    KitText(L.s("m6.snap.top"), .smallStrong)
                    ForEach(c.top) { r in row(r, in: c.id) }
                }
                KitText(L.s("m6.snap.folders"), .smallStrong)
                ForEach(c.rows) { r in row(r, in: c.id) }
            }
        case .failed(let e):
            ToolFailure(error: e)
        default:
            ShimmerRows(count: 4)
        }
    }

    private func row(_ r: SnapRow, in id: String) -> some View {
        let status: (SessionStatus, String)? =
            switch r.state {
            case "new": (.working, L.s("m6.snap.new"))
            case "gone": (.done, L.s("m6.snap.gone"))
            case "changed": (.waiting, L.s("m6.snap.changed"))
            default: nil
            }
        return ToolRow(
            r.path, subtitle: L.f("m6.snap.sizes", DiskFormat.size(r.before), DiskFormat.size(r.after)), meta: SnapModel.deltaText(r.delta), status: status
        ) {
            IconButton(.folder, label: L.s("m6.snap.openFolder"), size: .sm) { Task { await model.open(id, path: r.path) } }
        }
    }

    static func when(_ ms: Double) -> String {
        let f = DateFormatter()
        f.locale = L.locale
        f.dateStyle = .medium
        f.timeStyle = .short
        return f.string(from: Date(timeIntervalSince1970: ms / 1000))
    }
}
