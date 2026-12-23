import SwiftUI
import OrreryBridge
import OrreryUI

extension SettingsModel {
    func cardAction(_ card: ConnectCard) {
        switch card {
        case .phone:
            if ConnectCardState.of(card, channels.value(card.channel)).primary {
                open(.pairPhone)
            } else {
                manageOpen.toggle()
            }
        case .telegram: open(.telegram)
        case .devices:
            if let onPairDevice {
                onPairDevice()
            } else {
                _ = navigate(to: "devices")
            }
        case .github: _ = navigate(to: "github")
        }
    }
}

struct ConnectCards: View {
    @Bindable var model: SettingsModel

    var body: some View {
        VStack(spacing: 0) {
            ForEach(ConnectCard.allCases) { row($0) }
        }
        .modifier(SetCard())
    }

    private func row(_ card: ConnectCard) -> some View {
        let load = model.channels.load(card.channel)
        let state = ConnectCardState.of(card, load.value)
        let locked = card.gate.map { model.lock($0) != nil } ?? false
        return HStack(spacing: Space.lg) {
            KitIcon(card.icon, size: .lg, tone: .secondary)
            VStack(alignment: .leading, spacing: Space.xs) {
                KitText(L.s(card.titleKey), .bodyStrong)
                KitText(L.s(card.subKey), .small, tone: .tertiary, lines: 2)
                status(card, load, state)
                    .frame(minHeight: Size.chip, alignment: .leading)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            VStack(alignment: .trailing, spacing: Space.xs) {
                KitButton(L.s(state.action), variant: state.primary ? .primary : .secondary, disabled: locked, id: "k1-card-\(card.id)") { model.cardAction(card) }
                    .accessibilityLabel([L.s(card.titleKey), L.s(state.action)].joined(separator: ", "))
                if card == .phone, !state.primary {
                    KitButton(L.s("k1.card.phone.more"), icon: .plus, variant: .ghost, disabled: locked, id: "k1-card-phone-more") { model.open(.pairPhone) }
                }
            }
        }
        .padding(.vertical, Space.lg)
        .hairline(.bottom)
        .accessibilityElement(children: .contain)
        .settingsFlash(model.flash == card.rawValue)
    }

    @ViewBuilder private func status(_ card: ConnectCard, _ load: Load<JSONValue>, _ state: ConnectCardState) -> some View {
        switch load {
        case .idle, .loading: Shimmer(width: 140)
        case .failed(let e):
            HStack(spacing: Space.sm) {
                Chip(L.s(e.key), icon: .error, tone: .status(.error))
                KitButton(L.s("action.retry"), icon: .refresh, variant: .ghost, id: "k1-card-retry-\(card.id)") { Task { await model.channels.fetch(card.channel) } }
            }
        case .ready:
            Chip(state.arg.map { L.f(state.key, $0) } ?? L.s(state.key), icon: SetupIcon.of(state.status), tone: state.status == .idle ? .tertiary : .status(state.status))
        }
    }
}

struct ManageHead: View {
    @Bindable var model: SettingsModel

    var body: some View {
        let open = model.manageOpen
        VStack(alignment: .leading, spacing: Space.xs) {
            Button { model.manageOpen.toggle() } label: {
                HStack(spacing: Space.sm) {
                    KitIcon(open ? .chevronDown : .chevronRight, size: .sm, tone: .secondary)
                    KitText(L.s("k1.manage.title"), .title)
                    Spacer(minLength: 0)
                }
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityLabel(L.s("k1.manage.title"))
            .accessibilityValue(L.s(open ? "set2.expanded" : "set2.collapsed"))
            .kitID("button", "k1-manage")
            if !open { KitText(L.s("k1.manage.hint"), .small, tone: .tertiary, lines: 2) }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}
