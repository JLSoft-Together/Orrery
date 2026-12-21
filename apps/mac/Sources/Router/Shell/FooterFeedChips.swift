import SwiftUI
import OrreryBridge
import OrreryUI

struct PhoneChip: View {
    let app: AppModel

    var body: some View {
        if let p = app.shell.feeds.phone, p.show {
            let alert = p.tone == .alert
            let live = p.tone == .live
            Button { app.openSettings("remote") } label: {
                HStack(spacing: Space.xs) {
                    KitIcon(alert ? .shield : .phone, size: .sm, tone: alert ? .status(.error) : live ? .status(.done) : .secondary)
                    KitText(alert ? L.f("phone.chip.blocked", Int(p.blocked)) : L.f("phone.chip.count", p.count), alert || live ? .smallStrong : .small, tone: alert || live ? .primary : .secondary).fixedSize()
                    if p.pushMuted { KitIcon(.snooze, size: .sm, tone: .tertiary) }
                }
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .help(L.f("phone.chip.help", Int(p.connected), Int(p.paired)) + (p.pushMuted ? ", " + L.s("phone.chip.pushOff") : ""))
            .accessibilityElement(children: .combine)
            .accessibilityAddTraits(.isButton)
            .kitID("chip", "phone")
        }
    }
}

struct CliChip: View {
    let app: AppModel

    var body: some View {
        let feeds = app.shell.feeds
        if !feeds.cliOutdated.isEmpty {
            Button { feeds.cliOpen.toggle() } label: {
                HStack(spacing: Space.xs) {
                    KitIcon(.mcpMissing, size: .sm, tone: .status(.waiting))
                    KitText(L.s("cli.chip"), .smallStrong, tone: .primary).fixedSize()
                }
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .help(L.s("cli.chip.help"))
            .accessibilityElement(children: .combine)
            .accessibilityAddTraits(.isButton)
            .kitID("chip", "cli")
            .popover(isPresented: Binding(get: { feeds.cliOpen }, set: { feeds.cliOpen = $0 }), arrowEdge: .top) {
                CliPopover(app: app)
            }
        }
    }
}

struct CliPopover: View {
    let app: AppModel

    var body: some View {
        let feeds = app.shell.feeds
        let onShell = app.workspace.focusedTab?.source == .shell
        PopoverCard(width: 320, id: "cli") {
            VStack(alignment: .leading, spacing: Space.md) {
                HStack(spacing: Space.sm) {
                    KitText(L.s("cli.pop.title"), .bodyStrong)
                    Spacer(minLength: Space.sm)
                    KitButton(feeds.cliChecking ? L.s("cli.pop.checking") : L.s("cli.pop.refresh"), icon: .refresh, disabled: feeds.cliChecking, id: "cli.refresh") {
                        Task { await feeds.loadCli(app.channels, force: true) }
                    }
                }
                ForEach(feeds.cli) { row in
                    VStack(alignment: .leading, spacing: Space.xs) {
                        HStack(spacing: Space.sm) {
                            KitIcon(row.id == "codex" ? .codex : .claude, size: .sm, tone: .secondary)
                            KitText(L.s("launch.agent.\(row.id)"), .smallStrong, tone: .secondary)
                            Spacer(minLength: Space.sm)
                            let s: SessionStatus = row.outdated ? .waiting : .done
                            KitIcon(row.outdated ? .mcpMissing : .check, size: .sm, tone: .status(s))
                            KitText(L.s(row.outdated ? "cli.pop.older" : row.newer ? "cli.pop.newer" : "cli.pop.match"), .small, tone: .status(s))
                        }
                        KitText(L.f("cli.pop.versions", row.installed, row.verified), .small, tone: .tertiary)
                        if row.outdated {
                            HStack(spacing: Space.sm) {
                                KitButton(L.s("cli.pop.update"), icon: .terminal, id: "cli.update.\(row.id)") { type(ChipCore.updateCommand(row.id)) }
                                KitButton(L.s("cli.pop.doctor"), icon: .terminal, id: "cli.doctor.\(row.id)") { type(ChipCore.doctorCommand(row.id)) }
                            }
                        }
                    }
                }
                InlineNote(L.s(onShell ? "cli.pop.note" : "cli.pop.noPane"), tone: .tertiary, icon: .terminal)
            }
            .padding(Space.lg)
        }
    }

    private func type(_ command: String) {
        if app.typeCliCommand(command) { app.shell.feeds.cliOpen = false }
    }
}

struct SysPopover: View {
    let app: AppModel
    let cpu: Int

    var body: some View {
        let warn = SysSample.warn(cpu)
        let s: SessionStatus = warn ? .waiting : .done
        let ports = app.portConflicts.count
        PopoverCard(width: 280, id: "sys") {
            VStack(alignment: .leading, spacing: Space.md) {
                KitText(L.s("sys.pop.title"), .bodyStrong)
                HStack(spacing: Space.sm) {
                    KitText(L.s("sys.pop.cpu"), .small, tone: .tertiary).frame(width: Size.quotaLabel * 2, alignment: .leading)
                    Meter(fraction: Double(cpu) / 100, tone: .status(s), width: Size.quotaBar)
                    KitIcon(Icon.status(s), size: .sm, tone: .status(s))
                    KitText(L.f("status.cpu", cpu), .small, tone: .status(s))
                }
                KitText(L.f("sys.pop.threads", app.shell.threads), .small, tone: .secondary)
                KitText(L.f("status.ram", StatusBarView.footprintMB()), .small, tone: .secondary)
                HStack(spacing: Space.sm) {
                    KitIcon(ports > 0 ? .clash : .check, size: .sm, tone: .status(ports > 0 ? .waiting : .done))
                    KitText(ports > 0 ? L.f("sys.pop.ports", ports) : L.s("sys.pop.noPorts"), .small, tone: ports > 0 ? .primary : .secondary)
                }
            }
            .padding(Space.lg)
        }
    }
}
