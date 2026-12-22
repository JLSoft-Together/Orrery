import SwiftUI
import OrreryBridge
import OrreryUI

struct MemoryView: View {
    let model: MemoryModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            HStack(spacing: Space.md) {
                KitText(summary, .small, tone: .secondary)
                Spacer(minLength: 0)
                KitButton(L.s("disk.reload"), icon: .refresh, variant: .ghost, disabled: model.killing) { Task { await model.load() } }
                KitButton(L.f("m6.mem.kill", model.picked.count), variant: .danger, disabled: model.killing || model.picked.isEmpty) {
                    Task { await model.kill() }
                }
            }
            if !model.picked.isEmpty { KitText(L.f("m6.selected", model.picked.count, DiskFormat.size(model.pickedBytes)), .caption, tone: .secondary) }
            ToolNoticeView(notice: model.notice)
            switch model.procs {
            case .ready(let rows) where rows.isEmpty:
                EmptyState(.ram, title: L.s("m6.mem.empty"), message: L.s("m6.mem.emptyBody"))
            case .ready(let rows):
                LazyVStack(alignment: .leading, spacing: 0) {
                    ForEach(rows) { r in row(r) }
                }
            case .failed(let e):
                ToolFailure(error: e) { Task { await model.load() } }
            default:
                ShimmerRows(count: 8)
            }
        }
        .task { await model.load() }
    }

    private var summary: String {
        guard let s = model.sample.value else { return L.s("m6.mem.loading") }
        let na = L.s("m6.mem.na")
        let cpu = s.cpu.map { String(format: "%.1f%%", $0) } ?? na
        let ram = s.ram.map { String(format: "%.1f%%", $0) } ?? na
        return L.f("m6.mem.summary", cpu, ram, DiskFormat.size(s.used), DiskFormat.size(s.total))
    }

    private func row(_ r: ProcRow) -> some View {
        var sub = ["pid \(r.pid)"]
        if let c = r.cpu { sub.append(String(format: "CPU %.1f%%", c)) }
        if let t = r.tag { sub.append(L.s("m6.mem.tag.\(t)")) }
        return ToolRow(
            r.name, subtitle: sub.joined(separator: ", "), meta: DiskFormat.size(r.ram), checked: model.picked[r.id] != nil,
            enabled: r.lock == nil && !model.killing, status: r.lock.map { (.waiting, DiskReason.text($0)) }, toggle: { model.toggle(r) }
        )
    }
}
