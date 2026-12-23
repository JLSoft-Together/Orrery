import AppKit
import SwiftUI
import OrreryBridge
import OrreryUI

struct TelegramSheet: View {
    let model: SettingsModel
    @Bindable var sheet: TeleSheetModel
    let dismiss: () -> Void

    private static let bodyMin: CGFloat = 168
    private static let moreHeight: CGFloat = 260

    var body: some View {
        DialogCard(.send, title: L.s("k1.tele.title"), dismiss: dismiss, size: .xl, id: "telegram") {
            switch model.channels.load(TelegramModel.state) {
            case .idle, .loading: ShimmerRows(count: 4).frame(height: Self.bodyMin)
            case .failed(let e):
                VStack(alignment: .leading, spacing: Space.md) {
                    ChannelErrorNote(error: e)
                    KitButton(L.s("action.retry"), icon: .refresh, id: "telegram-retry") { Task { await model.channels.fetch(TelegramModel.state) } }
                }
                .frame(minHeight: Self.bodyMin, alignment: .topLeading)
            case .ready: content
            }
        } footer: {
            Spacer(minLength: 0)
            KitButton(L.s(sheet.step == .done ? "k1.done" : "action.cancel"), variant: sheet.step == .done ? .primary : .secondary, id: "telegram-close", action: dismiss)
        }
        .onReceive(NotificationCenter.default.publisher(for: NSApplication.didBecomeActiveNotification)) { _ in
            Task { await sheet.windowFocused() }
        }
    }

    @ViewBuilder private var content: some View {
        let st = sheet.state
        let step = sheet.step
        FlowRow {
            ForEach(TeleSheetStep.allCases, id: \.self) { chip($0, step) }
        }
        VStack(alignment: .leading, spacing: Space.md) {
            switch step {
            case .token: tokenBody(st)
            case .start: startBody(st)
            case .done: doneBody(st)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        if let e = st.lastError { InlineNote(e, tone: .status(.error), icon: .toolFailed) }
        SetupNoteLine(desk: sheet.telegram.desk)
        if st.configured { moreBlock(st) }
    }

    private func chip(_ s: TeleSheetStep, _ current: TeleSheetStep) -> some View {
        let done = s.rawValue < current.rawValue || current == .done
        let now = s == current && !done
        return Chip("\(s.rawValue + 1). \(L.s(s.key))", icon: done ? .done : now ? .waiting : .idle, tone: done ? .status(.done) : now ? .status(.waiting) : .tertiary)
    }

    @ViewBuilder private func tokenBody(_ st: TeleState) -> some View {
        @Bindable var tele = sheet.telegram
        let idle = tele.desk.idle
        KitText(L.s("k1.tele.tokenHow"), .body, tone: .secondary, lines: 4)
        KitButton(L.s("k1.tele.father"), icon: .globe, id: "telegram-botfather") { model.openLink(TelegramModel.botFather) }
        if !st.keychain { InlineNote(L.s("m4.tele.err.keychain"), tone: .status(.error), icon: .error) }
        if let f = sheet.found {
            if let failure = f.failure {
                InlineNote(L.s(failure.key), tone: .status(.error), icon: .error)
                KitButton(L.s("action.retry"), icon: .refresh, id: "telegram-recheck") { Task { await sheet.recheck() } }
            } else if f.bad {
                InlineNote(L.f("k1.tele.clipBad", f.masked), tone: .status(.error), icon: .error)
            } else {
                InlineNote(L.s("k1.tele.clipFound"), tone: .status(.done), icon: .done)
                KitButton(f.bot.map { L.f("k1.tele.useBot", $0) } ?? L.f("k1.tele.useToken", f.masked), icon: .check, variant: .primary, disabled: f.bot == nil || !idle || !st.keychain, id: "telegram-use") { Task { await sheet.useFound() } }
            }
        } else {
            InlineNote(L.s("k1.tele.clipWait"), tone: .tertiary, icon: .waiting)
        }
        if sheet.manual || tele.editing {
            HStack(spacing: Space.md) {
                KitSecretField(L.s("m4.tele.tokenHint"), text: $tele.token, id: "settings-telegram-token") { Task { await sheet.useTyped() } }
                KitButton(L.s("m4.tele.save"), icon: .secret, disabled: !st.keychain || !idle, id: "telegram-token-save") { Task { await sheet.useTyped() } }
                if tele.editing { KitButton(L.s("action.cancel"), id: "telegram-token-cancel") { tele.edit(false) } }
            }
        } else {
            KitButton(L.s("k1.tele.manual"), variant: .ghost, id: "telegram-manual") { sheet.manual = true }
        }
    }

    @ViewBuilder private func startBody(_ st: TeleState) -> some View {
        let tele = sheet.telegram
        KitText(L.f("k1.tele.startHow", st.botLabel ?? L.s("m4.tele.noBot")), .body, tone: .secondary, lines: 3)
        if let p = tele.pairing {
            InlineNote(L.f("m4.tele.pairWaiting", SetupText.clock(tele.left)), tone: .status(.waiting), icon: .waiting)
            if let link = p.link {
                KitButton(L.s("m4.tele.pairOpen"), icon: .globe, variant: .primary, id: "telegram-pair-open") { model.openLink(link) }
            }
            KitText(L.f("m4.tele.pairHow", p.code, p.bot.map { "@\($0)" } ?? L.s("m4.tele.noBot")), .small, tone: .tertiary, lines: 2)
        } else {
            KitButton(L.s("k1.tele.again"), icon: .refresh, variant: .primary, disabled: !tele.desk.idle, id: "telegram-pair") { Task { await sheet.startPairing() } }
        }
    }

    @ViewBuilder private func doneBody(_ st: TeleState) -> some View {
        let tele = sheet.telegram
        InlineNote(L.f("k1.tele.done", st.botLabel ?? L.s("m4.tele.noBot"), st.owner ?? ""), tone: .status(.done), icon: .done)
        if st.receiving {
            InlineNote(L.s(sheet.testSent && !st.routes.isEmpty ? "k1.tele.recvTested" : "k1.tele.recvOn"), tone: .status(.done), icon: .done)
            if st.routes.isEmpty { InlineNote(L.s("m4.tele.noRoute"), tone: .status(.waiting), icon: .info) }
        } else {
            InlineNote(L.s("k1.tele.recvOff"), tone: .tertiary, icon: .idle)
            KitButton(L.s("k1.tele.recvTurnOn"), disabled: !tele.desk.idle, id: "telegram-recv-on") { Task { await tele.setFlag("receiving", true) } }
        }
    }

    @ViewBuilder private func moreBlock(_ st: TeleState) -> some View {
        Button { sheet.more.toggle() } label: {
            HStack(spacing: Space.sm) {
                KitIcon(sheet.more ? .chevronDown : .chevronRight, size: .sm, tone: .secondary)
                KitText(L.s("k1.tele.more"), .bodyStrong)
                Spacer(minLength: 0)
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .kitFocusable(outline: KitShape.control) { sheet.more.toggle() }
        .accessibilityLabel(L.s("k1.tele.more"))
        .accessibilityValue(L.s(sheet.more ? "set2.expanded" : "set2.collapsed"))
        .kitID("button", "telegram-more")
        if sheet.more {
            ScrollView(.vertical) {
                VStack(alignment: .leading, spacing: 0) {
                    TelegramAccountRows(tele: sheet.telegram, st: st)
                    TelegramSwitches(tele: sheet.telegram, st: st)
                    TelegramExtras(model: model)
                    TelegramRoutes(model: model, st: st)
                }
                .padding(.trailing, Space.md)
            }
            .frame(height: Self.moreHeight)
        } else {
            KitText(L.s("k1.tele.moreHint"), .small, tone: .tertiary, lines: 2)
        }
    }
}
