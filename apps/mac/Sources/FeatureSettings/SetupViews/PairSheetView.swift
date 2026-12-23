import SwiftUI
import OrreryBridge
import OrreryUI

struct PairPhoneSheet: View {
    @Bindable var sheet: PairSheetModel
    let dismiss: () -> Void

    private static let side: CGFloat = 264
    static func module(_ text: String) -> CGFloat {
        guard let m = QrModel(text) else { return Size.qrModule }
        return max(2, (side / CGFloat(m.width + 2 * QrModel.quiet)).rounded(.down))
    }

    var body: some View {
        ZStack {
            DialogCard(.phone, title: L.s("k1.pair.title"), dismiss: dismiss, size: .xl, id: "pair-phone") {
                SetupNoteLine(desk: sheet.remote.desk)
                content
            } footer: {
                footer
            }
            if sheet.askingAway {
                ConfirmCard(.shield, title: L.s("k1.pair.awayAskTitle"), message: L.s("k1.pair.awayAskBody"), confirmTitle: L.s("k1.pair.awayTurnOn")) {
                    Task { await sheet.confirmAway() }
                } cancel: {
                    sheet.askingAway = false
                }
            }
        }
    }

    @ViewBuilder private var content: some View {
        switch sheet.body {
        case .loading: ShimmerRows(count: 4).frame(height: Self.side)
        case .loadFailed(let e):
            VStack(alignment: .leading, spacing: Space.md) {
                ChannelErrorNote(error: e)
                KitButton(L.s("action.retry"), icon: .refresh, id: "pair-retry-load") { Task { await sheet.open() } }
            }
            .frame(minHeight: Self.side, alignment: .topLeading)
        case .enable:
            EmptyState(.phone, title: L.s("k1.pair.enableTitle"), message: L.s("k1.pair.enableBody"))
                .frame(maxWidth: .infinity)
                .frame(height: Self.side)
        case .code:
            HStack(alignment: .top, spacing: Space.x3) {
                codeBox.frame(width: Self.side)
                VStack(alignment: .leading, spacing: Space.lg) {
                    Segmented(PairTab.allCases.map { ($0, L.s($0.key)) }, selection: tabBinding, label: L.s("k1.pair.title"), id: "pair-tab")
                    if sheet.tab == .have { have } else { noApp }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
    }

    private var tabBinding: Binding<PairTab> {
        Binding(get: { sheet.tab }, set: { switchTab($0) })
    }

    private func switchTab(_ next: PairTab) {
        Task { @MainActor in await sheet.select(next) }
    }

    private var codeBox: some View {
        VStack(spacing: Space.md) {
            Group {
                if sheet.tab == .noApp { apkCode } else { pairCode }
            }
            .frame(width: Self.side, height: Self.side)
        }
    }

    @ViewBuilder private var pairCode: some View {
        switch sheet.pairing.phase {
        case .idle: Shimmer(width: Self.side / 2)
        case .starting: InlineNote(L.s("m4.remote.qr.starting"), tone: .tertiary, icon: .connecting)
        case .showing(let qr):
            KitQR(qr, name: "phone-pair", module: Self.module(qr), fixedContrast: true)
                .accessibilityElement(children: .ignore)
                .accessibilityLabel(L.s("m4.remote.qr.alt"))
        case .linking: InlineNote(L.s("m4.remote.qr.linking"), tone: .status(.waiting), icon: .waiting)
        case .paired(let name): InlineNote(L.f("m4.remote.qr.pairedName", name), tone: .status(.done), icon: .done).frame(maxWidth: .infinity)
        case .ended(let why): InlineNote(L.s(why.key), tone: .status(.error), icon: .error)
        }
    }

    @ViewBuilder private var apkCode: some View {
        if let link = sheet.apkLink {
            KitQR(link, name: "phone-apk", module: Self.module(link), fixedContrast: true)
                .accessibilityElement(children: .ignore)
                .accessibilityLabel(L.s("k1.pair.apkAlt"))
        } else if sheet.apkFailed {
            VStack(spacing: Space.md) {
                InlineNote(L.s("k1.pair.apkNone"), tone: .status(.error), icon: .error)
                KitButton(L.s("action.retry"), icon: .refresh, id: "pair-apk-retry") { Task { await sheet.loadApk() } }
            }
        } else {
            Shimmer(width: Self.side / 2)
        }
    }

    @ViewBuilder private var noApp: some View {
        KitText(L.s("k1.pair.apkHint"), .body, tone: .secondary, lines: 4)
    }

    @ViewBuilder private var have: some View {
        KitText(L.s("k1.pair.hint"), .body, tone: .secondary, lines: 3)
        HStack(spacing: Space.md) {
            if case .showing = sheet.pairing.phase {
                Chip(L.f("m4.remote.qr.left", SetupText.clock(sheet.pairing.left)), icon: .waiting, tone: .status(.waiting))
                KitButton(L.s(sheet.copied ? "k1.pair.copied" : "k1.pair.copy"), icon: sheet.copied ? .check : .copy, id: "pair-copy") { sheet.copyLink() }
            }
        }
        .frame(minHeight: Size.control, alignment: .leading)
        VStack(alignment: .leading, spacing: Space.sm) {
            KitText(L.s("k1.pair.roleGroup"), .smallStrong)
            Segmented(PhoneRole.allCases.map { ($0, L.s($0.key)) }, selection: Binding(get: { sheet.role }, set: { sheet.pick($0) }), label: L.s("k1.pair.roleGroup"), id: "pair-role")
            KitText(L.s("set.remote.role.\(sheet.role.rawValue).hint"), .small, tone: .tertiary, lines: 2)
        }
        away
        about
    }

    @ViewBuilder private var away: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            KitText(L.s("k1.pair.awayGroup"), .smallStrong)
            HStack(spacing: Space.md) {
                switch sheet.away {
                case .on: Chip(L.s("k1.pair.awayOn"), icon: .done, tone: .status(.done))
                case .busy:
                    Chip(L.s("k1.pair.awayBusy"), icon: .waiting, tone: .status(.waiting))
                    KitButton(L.s("action.cancel"), icon: .stop, id: "pair-away-cancel") { Task { await sheet.remote.cancelRelay() } }
                case .off:
                    Chip(L.s("k1.pair.awayOff"), icon: .idle, tone: .tertiary)
                    if sheet.accounts.isEmpty {
                        KitButton(L.s("k1.pair.awayTurnOn"), icon: .globe, disabled: !sheet.remote.desk.idle, id: "pair-away-on") { sheet.askAway() }
                    }
                }
            }
            if sheet.away == .off, !sheet.accounts.isEmpty {
                KitText(L.s("m4b.relay.pick"), .small, tone: .tertiary, lines: 2)
                FlowRow {
                    ForEach(sheet.accounts) { a in
                        KitButton(a.name, disabled: !sheet.remote.desk.idle, id: "pair-away-account-\(a.id)") { Task { await sheet.pickAccount(a.id) } }
                    }
                }
            }
        }
    }

    private var about: some View {
        VStack(alignment: .leading, spacing: Space.xs) {
            Button { sheet.aboutOpen.toggle() } label: {
                HStack(spacing: Space.xs) {
                    KitIcon(sheet.aboutOpen ? .chevronDown : .chevronRight, size: .sm, tone: .secondary)
                    KitText(L.s("k1.pair.about"), .small, tone: .secondary)
                }
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .focusEffectDisabled()
            .kitFocusable(outline: KitShape.control) { sheet.aboutOpen.toggle() }
            .accessibilityLabel(L.s("k1.pair.about"))
            .accessibilityValue(L.s(sheet.aboutOpen ? "set2.expanded" : "set2.collapsed"))
            .kitID("button", "pair-about")
            if sheet.aboutOpen { KitText(L.s("k1.pair.aboutBody"), .small, tone: .tertiary, lines: 4) }
        }
    }

    @ViewBuilder private var footer: some View {
        Spacer(minLength: 0)
        switch sheet.body {
        case .enable:
            KitButton(L.s("action.cancel"), id: "pair-cancel", action: dismiss)
            KitButton(L.s("k1.pair.enable"), icon: .phone, variant: .primary, disabled: sheet.enabling || !sheet.remote.desk.idle, id: "pair-enable") { Task { await sheet.enable() } }
        case .loading, .loadFailed:
            KitButton(L.s("action.cancel"), id: "pair-cancel", action: dismiss)
        case .code:
            if sheet.tab == .have {
                KitButton(L.s("k1.pair.newCode"), icon: .refresh, variant: .ghost, id: "pair-new") { sheet.newCode() }
            }
            KitButton(L.s(done ? "k1.done" : "m4.remote.qr.stop"), variant: .primary, id: "pair-done", action: dismiss)
        }
    }

    private var done: Bool {
        if sheet.tab == .noApp { return true }
        if case .paired = sheet.pairing.phase { return true }
        return false
    }
}
