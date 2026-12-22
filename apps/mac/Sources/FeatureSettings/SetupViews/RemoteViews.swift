import SwiftUI
import OrreryBridge
import OrreryUI

struct RemoteSection: View {
    @Bindable var model: SettingsModel

    var body: some View {
        let remote = model.remote
        SetupHint(L.s("set.remote.note"))
        SetupGate(store: model.channels, channel: "ccm:remote-status", rows: 5) {
            SetupNoteLine(desk: remote.desk)
            status(RemoteStatus(remote.statusJSON))
            PhonePairView(remote: remote)
            PhoneList(remote: remote, flash: model.flash == "remoteDevices")
            RemoteAccess(remote: remote, store: model.channels, flash: model.flash)
        }
    }

    @ViewBuilder private func status(_ s: RemoteStatus) -> some View {
        let remote = model.remote
        SettingsRow(L.s("set.remote.enable"), detail: L.s("set.remote.enableHint")) {
            KitSwitch(L.s("set.remote.enable"), id: "settings-remote-enable", isOn: Binding(get: { s.enabled }, set: { v in Task { await remote.setEnabled(v) } }))
                .disabled(!remote.desk.idle)
        }
        .settingsFlash(model.flash == "remote")
        SettingsRow(L.s("set.remote.listening")) { YesNo(on: s.listening) }
        SettingsRow(L.s("m4.remote.awake.title"), detail: L.s("m4.remote.awake.hint")) {
            KitSwitch(L.s("m4.remote.awake.title"), id: "settings-remote-awake", isOn: Binding(get: { remote.keepAwake }, set: { v in Task { await remote.setKeepAwake(v) } }))
                .disabled(!remote.desk.idle)
        }
        ValueRow(title: L.s("set.remote.relay"), value: L.s("set.remote.relay.\(s.relay)"))
        ValueRow(title: L.s("set.remote.address"), value: s.addressText)
        if let e = s.error { InlineNote(e, tone: .status(.error), icon: .toolFailed).padding(.vertical, Space.sm) }
    }
}

struct RemoteAskCard: View {
    let remote: RemoteModel

    var body: some View {
        if let a = remote.asking {
            let t = Self.texts(a)
            ConfirmCard(.shield, title: t.title, message: t.body, confirmTitle: t.ok, destructive: a.destructive) {
                Task { await remote.confirm() }
            } cancel: {
                remote.dropAsk()
            }
        }
    }

    static func texts(_ a: RemoteAsk) -> (title: String, body: String, ok: String) {
        switch a {
        case .enable: (L.s("set.remote.consentTitle"), L.s("set.remote.consentBody"), L.s("set.remote.consentOk"))
        case .raise(_, let name, let role):
            (L.f("m4.remote.role.raiseTitle", name, L.s(role.key)), L.s(role == .full ? "m4.remote.role.raiseFull" : "m4.remote.role.raiseChat"), L.s("m4.remote.role.raiseOk"))
        case .revoke(_, let name): (L.f("set.remote.revokeTitle", name), L.s("set.remote.revokeBody"), L.s("set.remote.revoke"))
        case .revokeAll: (L.s("m4.remote.revokeAll.title"), L.s("m4.remote.revokeAll.body"), L.s("m4.remote.revokeAll.ok"))
        case .unblock(let key): (L.f("m4.remote.block.unblockTitle", key), L.s("m4.remote.block.unblockBody"), L.s("m4.remote.block.unblock"))
        case .notMe(let who, _, _): (L.f("m4.remote.log.notMeTitle", who), L.s("m4.remote.log.notMeBody"), L.s("m4.remote.log.notMe"))
        case .block(let cidr, let ttl): (L.f("m4.remote.manual.title", cidr), L.f("m4.remote.manual.body", L.s(ttl.key)), L.s("m4.remote.manual.ok"))
        case .trust(let cidr): (L.f("m4.remote.trust.addTitle", cidr), L.s("m4.remote.trust.addBody"), L.s("m4.remote.trust.add"))
        case .relayToken, .relayClipboard, .relayQuick: (L.s("m4b.relay.onTitle"), L.s("m4b.relay.onBody"), L.s("m4b.relay.onOk"))
        case .relayOff: (L.s("m4b.relay.offTitle"), L.s("m4b.relay.offBody"), L.s("m4b.relay.offOk"))
        case .includeContent(_, let name): (L.f("m4b.push.includeTitle", name), L.f("m4b.push.includeBody", name), L.s("m4b.push.includeOk"))
        case .share(_, let names, let ttl): (L.f("m4b.share.createTitle", String(names.count), ShareLimits.text(ttl)), L.f("m4b.share.createBody", names.joined(separator: "; "), ShareLimits.text(ttl)), L.s("m4b.share.create"))
        case .revokeLink: (L.s("m4b.share.revokeTitle"), L.s("m4b.share.revokeBody"), L.s("m4b.share.revoke"))
        case .sendApk(_, let name): (L.f("m4b.apk.sendTitle", name), L.s("m4b.apk.sendBody"), L.s("m4b.apk.send"))
        case .removePush: (L.s("m4b.push.removeTitle"), L.s("m4b.push.removeBody"), L.s("m4b.push.remove"))
        }
    }
}

struct PhonePairView: View {
    let remote: RemoteModel

    var body: some View {
        let pair = remote.pairing
        SettingsRow(L.s("m4.remote.qr.title"), detail: remote.canPair ? nil : L.s("m4.remote.qr.off")) {
            if pair.running {
                KitButton(L.s("m4.remote.qr.stop"), icon: .stop, id: "remote-pair-stop") { pair.stop() }
            } else {
                KitButton(L.s("m4.remote.qr.make"), icon: .phone, variant: .primary, disabled: !remote.canPair, id: "remote-pair-start") { remote.startPairing() }
            }
        }
        switch pair.phase {
        case .idle: EmptyView()
        case .starting: InlineNote(L.s("m4.remote.qr.starting"), tone: .tertiary, icon: .connecting).padding(.vertical, Space.md)
        case .showing(let qr): code(qr, left: pair.left)
        case .linking: InlineNote(L.s("m4.remote.qr.linking"), tone: .status(.waiting), icon: .waiting).padding(.vertical, Space.md)
        case .paired(let name): InlineNote(L.f("m4.remote.qr.pairedName", name), tone: .status(.done), icon: .done).padding(.vertical, Space.md)
        case .ended(let why): InlineNote(L.s(why.key), tone: .status(.error), icon: .error).padding(.vertical, Space.md)
        }
    }

    private func code(_ qr: String, left: Int) -> some View {
        VStack(spacing: Space.md) {
            KitQR(qr, name: "phone-pair", fixedContrast: true)
                .accessibilityElement(children: .ignore)
                .accessibilityLabel(L.s("m4.remote.qr.alt"))
            KitText(L.s("m4.remote.qr.scan"), .small, tone: .secondary, lines: 2)
            Chip(L.f("m4.remote.qr.left", SetupText.clock(left)), icon: .waiting, tone: .status(.waiting))
        }
        .frame(maxWidth: .infinity)
        .padding(.vertical, Space.lg)
    }
}

struct PhoneList: View {
    let remote: RemoteModel
    let flash: Bool

    var body: some View {
        let list = remote.phones
        SectionLabel(L.f("set.remote.devicesCount", list.count))
        if list.isEmpty {
            EmptyState(.phone, title: L.s("set.remote.emptyTitle"), message: L.s("set.remote.emptyBody"))
                .frame(maxWidth: .infinity)
                .padding(.vertical, Space.md)
        } else {
            ForEach(list) { d in
                PhoneRow(remote: remote, phone: d).settingsFlash(flash)
            }
            SettingsRow(L.s("m4.remote.revokeAll.button"), detail: L.s("m4.remote.role.hint")) {
                KitButton(L.s("m4.remote.revokeAll.button"), icon: .trash, variant: .danger, disabled: !remote.desk.idle, id: "remote-revoke-all") { remote.ask(.revokeAll) }
            }
        }
    }
}

struct PhoneRow: View {
    @Bindable var remote: RemoteModel
    let phone: PairedDevice

    var body: some View {
        let free = remote.desk.idle && !phone.revoking
        VStack(alignment: .leading, spacing: Space.sm) {
            HStack(spacing: Space.md) {
                KitIcon(.phone, size: .md, tone: .secondary)
                if remote.renaming == phone.id {
                    KitTextField(L.s("m4.remote.rename.hint"), text: $remote.alias, autoFocus: true, id: "remote-rename-field", onSubmit: { Task { await remote.saveName() } })
                    KitButton(L.s("action.cancel"), id: "remote-rename-cancel") { remote.rename(nil) }
                    KitButton(L.s("m4.remote.rename.save"), variant: .primary, disabled: !free, id: "remote-rename-save") { Task { await remote.saveName() } }
                } else {
                    VStack(alignment: .leading, spacing: Space.xxs) {
                        KitText(phone.name, .body)
                        let sub = [phone.platform, phone.model ?? ""].filter { !$0.isEmpty }.joined(separator: ", ")
                        if !sub.isEmpty { KitText(sub, .small, tone: .tertiary) }
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                    state
                }
            }
            FlowRow {
                Segmented(PhoneRole.allCases.map { ($0, L.s($0.key)) }, selection: role, label: L.s("set.remote.devices"), id: "remote-role-\(phone.id)")
                    .disabled(!free)
                KitButton(L.s("m4.remote.check.button"), icon: .port, disabled: phone.revoking || remote.checks[phone.id] == .running, id: "remote-check-\(phone.id)") { Task { await remote.check(phone.id) } }
                KitButton(L.s("m4.remote.rename.button"), icon: .rename, disabled: !free, id: "remote-rename-\(phone.id)") { remote.rename(phone) }
                KitButton(L.s("set.remote.revoke"), icon: .trash, variant: .danger, disabled: !free, id: "remote-revoke-\(phone.id)") { remote.ask(.revoke(id: phone.id, name: phone.name)) }
            }
            check
        }
        .padding(.vertical, Space.md)
        .hairline(.bottom)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(phone.name)
    }

    private var role: Binding<PhoneRole> {
        Binding(get: { phone.phoneRole }, set: { next in Task { await remote.setRole(phone, next) } })
    }

    @ViewBuilder private var state: some View {
        if phone.revoking {
            Chip(L.s("m4.remote.phone.revoking"), icon: .waiting, tone: .status(.waiting))
        } else {
            Chip(L.s(phone.connected ? "set.remote.connected" : "set.remote.idle"), icon: phone.connected ? .live : .idle, tone: phone.connected ? .status(.working) : .tertiary)
        }
    }

    @ViewBuilder private var check: some View {
        switch remote.checks[phone.id] {
        case nil: EmptyView()
        case .running: Chip(L.s("m4.remote.check.connecting"), icon: .connecting, tone: .tertiary)
        case .failed: InlineNote(L.f("m4.remote.failed", "device"), tone: .status(.error), icon: .error)
        case .done(let lan, let relay, let push):
            FlowRow {
                probe("m4.remote.check.lan", lan)
                probe("m4.remote.check.relay", relay)
                probe("m4.remote.check.push", push)
            }
        }
    }

    private func probe(_ label: String, _ p: PhoneProbe) -> some View {
        let extra = p.ms.map { L.f("m4.remote.check.ms", String($0)) } ?? p.code
        let text = [L.s(p.key), extra].compactMap { $0 }.joined(separator: ", ")
        return Chip("\(L.s(label)): \(text)", icon: SetupIcon.of(p.status), tone: p.status == .idle ? .tertiary : .status(p.status))
    }
}

enum SetupIcon {
    static func of(_ s: SessionStatus) -> Icon {
        switch s {
        case .done: .done
        case .error: .error
        case .waiting: .waiting
        case .idle: .idle
        default: .unknown
        }
    }
}
