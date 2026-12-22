import SwiftUI
import Darwin
import OrreryBridge
import OrreryUI

struct StatusBarView: View {
    let app: AppModel
    @State private var ramMB: Int = 0

    var body: some View {
        let state = app.monitor.state
        HStack(spacing: Dim.StatusBar.gap) {
            HStack(spacing: Dim.StatusBar.quotaGap) {
                QuotaChip(app: app, id: "claude", name: L.s("status.claude"), icon: .claude, limits: state.limits)
                QuotaChip(app: app, id: "codex", name: L.s("status.codex"), icon: .codex, limits: state.codexLimits)
            }
            ForEach(app.shell.accounts) { AccountChip(app: app, menu: $0) }
            Spacer(minLength: Space.md)
            PaletteHintChip(app: app)
            ShareChip(app: app)
            InboxChip(app: app)
            PhoneChip(app: app)
            CliChip(app: app)
            CiStatusChip(app: app)
            headerChips
            connection
            SysChip(app: app)
            Hairline(vertical: true, length: Space.xxl)
            item(.ram, L.f("status.ram", ramMB))
            item(.terminal, L.f("status.terminals", app.workspace.layout.allTabs.count))
            item(.sessions, L.f("status.sessions", state.terminals.count))
            item(.hosts, L.f("status.hosts", 1 + app.hub.peers.filter { $0.info.reach == .online }.count))
        }
        .padding(.horizontal, Dim.StatusBar.padX)
        .frame(height: Dim.StatusBar.height)
        .kitSurface(.chrome)
        .onChange(of: app.clock.now, initial: true) { old, now in
            if ramMB == 0 || now.timeIntervalSince(old) >= 30 || app.clock.ticks % 3 == 0 { ramMB = Self.footprintMB() }
            if NSApp?.occlusionState.contains(.visible) == true { app.followStatus() }
        }
        .onChange(of: app.focusedLocalCwd) { app.followStatus() }
        .task { await app.shell.loadAccounts(app.channels) }
        .task {
            while !Task.isCancelled {
                if NSApp.occlusionState.contains(.visible) {
                    await app.shell.feeds.loadPhone(app.channels)
                    await app.shell.feeds.loadCli(app.channels)
                }
                try? await Task.sleep(for: .seconds(60))
            }
        }
        .task {
            while !Task.isCancelled {
                if NSApp.occlusionState.contains(.visible) { app.shell.sample() }
                try? await Task.sleep(for: .seconds(3))
            }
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
        return StatusButton(app: app, icon: icon, text: text, tone: tone)
    }

    private func item(_ icon: Icon, _ text: String) -> some View {
        HStack(spacing: Space.xs) {
            KitIcon(icon, size: .sm, tone: .secondary)
            KitText(text, .small, tone: .secondary).fixedSize()
        }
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
