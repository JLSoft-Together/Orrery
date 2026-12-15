import SwiftUI
import Darwin
import OrreryBridge
import OrreryUI

struct StatusBarView: View {
    let app: AppModel
    @State private var ramMB: Int = 0

    var body: some View {
        let state = app.monitor.state
        HStack(spacing: Space.xxl) {
            quota(L.s("status.claude"), icon: .claude, window: state.limits?.fiveHour, tone: .status(.working))
            quota(L.s("status.codex"), icon: .codex, window: state.codexLimits?.fiveHour, tone: .status(.waiting))
            Spacer(minLength: Space.md)
            headerChips
            connection
            Hairline(vertical: true, length: Space.xxl)
            item(.ram, L.f("status.ram", ramMB))
            item(.terminal, L.f("status.terminals", app.workspace.layout.allTabs.count))
            item(.sessions, L.f("status.sessions", state.terminals.count))
            item(.hosts, L.f("status.hosts", 1 + app.hub.peers.filter { $0.info.reach == .online }.count))
        }
        .padding(.horizontal, Space.xl)
        .frame(height: Size.statusBar)
        .kitSurface(.chrome)
        .hairline(.top)
        .onChange(of: app.clock.now, initial: true) { old, now in
            if ramMB == 0 || now.timeIntervalSince(old) >= 30 || app.clock.ticks % 3 == 0 { ramMB = Self.footprintMB() }
        }
    }

    @ViewBuilder private var headerChips: some View {
        let header = app.core.header
        ForEach(HeaderChips.counts(header)) { c in
            Chip(L.f(c.key, c.count), icon: Icon.status(c.status), tone: .status(c.status))
        }
        if let w = HeaderChips.worst(header) {
            Chip(L.f("status.worst", L.s("launch.agent.\(w.provider.rawValue)"), w.left), icon: .quota, tone: w.stale ? .tertiary : .status(w.status))
        }
    }

    private var connection: some View {
        let (icon, text, tone): (Icon, String, Tone) = {
            switch app.monitor.connection {
            case .live: return (.live, L.s("conn.live"), .status(.done))
            case .fixture: return (.fixture, L.s("conn.fixture"), .tertiary)
            case .connecting: return (.connecting, app.monitor.fromCache ? L.s("conn.cached") : L.s("conn.connecting"), .tertiary)
            case .offline(let s): return (.offline, L.f("conn.offline", s), .status(.error))
            }
        }()
        return HStack(spacing: Space.xs) {
            KitIcon(icon, size: .sm, tone: tone)
            KitText(text, .small, tone: .secondary)
        }
        .help(app.monitor.sourceLabel)
        .accessibilityElement(children: .combine)
    }

    private func item(_ icon: Icon, _ text: String) -> some View {
        HStack(spacing: Space.xs) {
            KitIcon(icon, size: .sm, tone: .secondary)
            KitText(text, .small, tone: .secondary).fixedSize()
        }
    }

    private func quota(_ name: String, icon: Icon, window: LimitWindow?, tone: Tone) -> some View {
        HStack(spacing: Space.sm) {
            KitIcon(icon, size: .sm, tone: .secondary)
            KitText(name, .small, tone: .secondary)
            Meter(fraction: (window?.usedPct ?? 0) / 100, tone: tone)
            if let window {
                KitText(String(Int(window.usedPct.rounded())) + "%", .small, tone: .secondary)
                let reset = Format.until(window.resetsAt)
                if !reset.isEmpty { KitText(reset, .small, tone: .tertiary) }
                if let full = QuotaForecast.fullAt(window) {
                    Chip(L.f("status.fullAt", full.formatted(date: .omitted, time: .shortened)), icon: .quota, tone: .status(.waiting))
                        .help(L.s("status.fullAt.help"))
                }
            } else {
                KitText(L.s("status.noData"), .small, tone: .tertiary)
            }
        }
        .accessibilityElement(children: .combine)
    }

    static func footprintMB() -> Int {
        var info = task_vm_info_data_t()
        var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<natural_t>.size)
        let kr = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) { task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count) }
        }
        return kr == KERN_SUCCESS ? Int(info.phys_footprint / 1_048_576) : 0
    }
}
