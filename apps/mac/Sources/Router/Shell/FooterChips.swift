import SwiftUI
import OrreryBridge
import OrreryUI

struct PaletteHintChip: View {
    let app: AppModel

    var body: some View {
        Button { app.perform(.palette) } label: {
            HStack(spacing: Space.sm) {
                KitText(L.s("cmd.palette"), .small, tone: .secondary)
                if app.settings.prefs.flag("keyHints") { KeyHint(CommandId.palette.shortcut!) }
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(L.s("cmd.palette"))
        .kitID("chip", "paletteHint")
    }
}

struct ShareChip: View {
    let app: AppModel

    var body: some View {
        let on = app.shell.share.on
        Button { app.toggleShare() } label: {
            HStack(spacing: Space.xs) {
                KitIcon(on ? .shareOn : .read, size: .sm, tone: on ? .status(.waiting) : .secondary)
                KitText(L.s("share.chip"), on ? .smallStrong : .small, tone: on ? .primary : .secondary)
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .help(L.f("share.chip.help", CommandId.shareMode.shortcut?.display ?? ""))
        .accessibilityValue(L.s(on ? "share.state.on" : "share.state.off"))
        .accessibilityAddTraits(on ? [.isButton, .isSelected] : .isButton)
        .kitID("chip", "share")
    }
}

struct SysChip: View {
    let app: AppModel

    var body: some View {
        if let cpu = app.shell.cpu, app.shell.sysEnabled {
            let warn = SysSample.warn(cpu)
            Button { app.shell.feeds.sysOpen.toggle() } label: {
                HStack(spacing: Space.xs) {
                    KitIcon(warn ? .shield : .resources, size: .sm, tone: warn ? .status(.waiting) : .secondary)
                    KitText(L.f("status.cpu", cpu), warn ? .smallStrong : .small, tone: warn ? .primary : .secondary).fixedSize()
                }
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .help(L.f("status.cpu.help", cpu, app.shell.threads))
            .accessibilityElement(children: .combine)
            .accessibilityAddTraits(.isButton)
            .kitID("chip", "sys")
            .popover(isPresented: Binding(get: { app.shell.feeds.sysOpen }, set: { app.shell.feeds.sysOpen = $0 }), arrowEdge: .top) {
                SysPopover(app: app, cpu: cpu)
            }
        }
    }
}

struct AccountChip: View {
    let app: AppModel
    let menu: AccountChipMenu

    private var label: String {
        let base = menu.label.email.map(Self.short) ?? L.s("settings.accounts.thisMachine")
        return menu.label.kind == "auto" ? "\(L.s("set.accounts.auto")), \(base)" : base
    }

    static func short(_ email: String) -> String {
        email.count > 22 ? String(email.prefix(21)) + "…" : email
    }

    var body: some View {
        Button { app.shell.accountOpen = app.shell.accountOpen == menu.provider ? nil : menu.provider } label: {
            HStack(spacing: Space.xs) {
                KitIcon(.account, size: .sm, tone: .secondary)
                KitText(label, .small, tone: .secondary)
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel("\(L.s("launch.agent.\(menu.provider)")), \(label)")
        .kitID("chip", "account.\(menu.provider)")
        .popover(isPresented: Binding(get: { app.shell.accountOpen == menu.provider }, set: { if !$0 { app.shell.accountOpen = nil } }), arrowEdge: .top) { picker }
    }

    private var picker: some View {
        PopoverCard(width: 280, id: "account.\(menu.provider)") {
            VStack(alignment: .leading, spacing: Space.xxs) {
                KitText(L.s("launch.agent.\(menu.provider)"), .smallStrong, tone: .secondary).padding(.horizontal, Space.md).padding(.vertical, Space.xs)
                if let auto = menu.autoRow { row(AccountChips.autoId, L.s("set.accounts.auto"), checked: auto) }
                ForEach(menu.rows) { r in
                    row(r.id, r.email ?? L.s("settings.accounts.thisMachine"), checked: r.checked, dim: !r.loggedIn)
                }
                if let err = app.shell.accountError {
                    KitText(L.s(err), .small, tone: .status(.error), lines: 2)
                        .padding(.horizontal, Space.md)
                        .accessibilityAddTraits(.isStaticText)
                }
            }
            .padding(Space.sm)
        }
    }

    private func row(_ id: String, _ title: String, checked: Bool, dim: Bool = false) -> some View {
        ListRow(title, selected: checked, onTap: {
            guard !checked else { return }
            app.noteAccountUse()
            Task { await app.shell.pickAccount(app.channels, provider: menu.provider, id: id) }
        }) {
            KitIcon(checked ? .check : .minus, size: .sm, tone: checked ? .accent : .tertiary)
        } trailing: {
            if dim { KitText(L.s("set.accounts.out"), .small, tone: .tertiary) }
        }
    }
}
