import SwiftUI
import OrreryBridge
import OrreryUI

struct RemoteAwayGroups: View {
    let model: SettingsModel

    var body: some View {
        let remote = model.remote
        SetGroup(L.s("m4b.relay.title")) {
            SetupGate(store: model.channels, channel: "ccm:remote-relay-status", rows: 3) {
                RelayBlock(remote: remote)
            }
            .settingsFlash(model.flash == "remoteRelay")
        }
        SetGroup(L.s("m4b.push.title")) {
            SetupGate(store: model.channels, channel: "ccm:remote-push-status", rows: 3) {
                PushBlock(remote: remote, pick: { model.pickPushFiles() })
            }
            .settingsFlash(model.flash == "remotePush")
        }
    }
}

struct RemoteShareGroups: View {
    let model: SettingsModel

    var body: some View {
        let remote = model.remote
        SetGroup(L.s("m4b.share.title")) {
            SetupGate(store: model.channels, channel: "ccm:remote-guest", rows: 3) {
                ShareBlock(remote: remote)
            }
            .settingsFlash(model.flash == "remoteShare")
        }
        SetGroup(L.s("m4b.install.title")) {
            SetupGate(store: model.channels, channel: "ccm:remote-install", rows: 3) {
                InstallBlock(remote: remote)
            }
            .settingsFlash(model.flash == "remoteApk")
        }
        SetGroup(L.s("m4b.apk.title")) {
            SetupGate(store: model.channels, channel: "ccm:run-sessions", rows: 2) {
                ApkBlock(remote: remote)
            }
            .settingsFlash(model.flash == "remoteApk")
        }
    }
}

struct PushBlock: View {
    let remote: RemoteModel
    var pick: () -> Void = {}

    var body: some View {
        let push = remote.pushState
        SetupNoteLine(desk: remote.desk)
        SettingsRow(L.s("m4b.push.configured"), detail: push.project ?? L.s("m4b.push.setupHint")) { YesNo(on: push.configured) }
        if let e = push.error { InlineNote(L.f("m4.remote.failed", e), tone: .status(.error), icon: .error) }
        FlowRow {
            KitButton(L.s(push.configured ? "m4b.push.replace" : "m4b.push.setup"), icon: .secret, disabled: !remote.desk.idle, id: "remote-push-setup") { pick() }
            if push.configured {
                KitButton(L.s("m4b.push.remove"), icon: .trash, variant: .danger, disabled: !remote.desk.idle, id: "remote-push-remove") { remote.ask(.removePush) }
            }
        }
        .padding(.vertical, Space.sm)
        if remote.phones.isEmpty { SetupHint(L.s("m4b.push.noPhones")) }
        ForEach(remote.phones) { phone($0, push) }
    }

    @ViewBuilder private func phone(_ p: PairedDevice, _ push: PushState) -> some View {
        let idle = remote.desk.idle && !p.revoking
        if !p.hasPush {
            ValueRow(title: p.name, value: L.s("m4b.push.none"))
        } else {
            SettingsRow(p.name, detail: L.f("m4b.push.phoneHint", p.push, L.s(p.pushContent ? "m4b.push.contentOn" : "m4b.push.contentOff"))) {
                HStack(spacing: Space.sm) {
                    KitButton(L.s("m4b.push.test"), icon: .send, disabled: !idle || !p.pushOn || !push.configured, id: "remote-push-test-\(p.id)") { Task { await remote.testPush(p) } }
                    KitSwitch("\(L.s("m4b.push.title")), \(p.name)", id: "remote-push-\(p.id)", isOn: Binding(get: { p.pushOn }, set: { v in Task { await remote.setPush(p, v) } }))
                        .disabled(!idle)
                }
            }
            SettingsRow(L.f("m4b.push.include", p.name), detail: L.s(note(p))) {
                KitSwitch(L.f("m4b.push.include", p.name), id: "remote-push-content-\(p.id)", isOn: Binding(get: { p.contentShown }, set: { v in Task { await remote.setContent(p, v) } }))
                    .disabled(!idle || !p.pushOn || !p.contentSwitchable)
            }
        }
    }

    private func note(_ p: PairedDevice) -> String {
        if !p.pushContentPhone { return "m4b.push.includePhoneOff" }
        return p.pushContentReady ? "m4b.push.includeHint" : "m4b.push.includeOld"
    }
}

struct ShareBlock: View {
    @Bindable var remote: RemoteModel

    var body: some View {
        let now = remote.now().timeIntervalSince1970
        SetupNoteLine(desk: remote.desk)
        SetupHint(L.s("m4b.share.hint"))
        if !remote.canShare { InlineNote(L.s("m4b.share.needRelay"), tone: .status(.waiting), icon: .waiting).padding(.vertical, Space.sm) }
        if let made = remote.created, made.exp > now {
            SettingsRow(L.s("m4b.share.created"), detail: L.f("m4b.share.createdHint", ShareLimits.text(Int(made.exp - now)))) {
                HStack(spacing: Space.sm) {
                    KitButton(L.s("m4b.share.copy"), icon: .copy, variant: .primary, id: "remote-share-copy") { remote.copyCreated() }
                    KitButton(L.s("m4b.share.close"), id: "remote-share-close") { remote.closeCreated() }
                }
            }
        }
        links(now)
        if remote.canShare { form }
    }

    @ViewBuilder private func links(_ now: Double) -> some View {
        let list = remote.guestLinks
        let titles = Dictionary(remote.sharePanes().map { ($0.key, $0.label) }, uniquingKeysWith: { a, _ in a })
        if list.isEmpty { SetupHint(L.s("m4b.share.empty")) }
        ForEach(list) { l in
            let names = l.panes.compactMap { titles[$0] }
            let detail = L.f("m4b.share.linkDetail", String(l.panes.count), ShareLimits.text(Int(max(60, l.exp - now))))
            SettingsRow(names.isEmpty ? detail : names.joined(separator: "; "), detail: names.isEmpty ? nil : detail) {
                HStack(spacing: Space.sm) {
                    Chip(L.s(l.stateKey(now)), icon: l.live ? .live : .idle, tone: l.live ? .status(.working) : .tertiary)
                    KitButton(L.s("m4b.share.revoke"), icon: .trash, variant: .danger, disabled: !remote.desk.idle, id: "remote-share-revoke-\(l.id)") { remote.ask(.revokeLink(l.id)) }
                }
            }
        }
    }

    @ViewBuilder private var form: some View {
        let panes = remote.sharePanes()
        if panes.isEmpty {
            SetupHint(L.s("m4b.share.noPanes"))
        } else {
            SetupHead(L.s("m4b.share.pick"))
            ForEach(panes) { p in
                let on = remote.shareKeys.contains(p.key)
                SettingsRow(p.label) {
                    KitSwitch(p.label, id: "remote-share-pane-\(p.key)", isOn: Binding(get: { on }, set: { _ in remote.toggleShare(p.key) }))
                }
            }
            FlowRow {
                KitText(L.s("m4b.share.ttl"), .small, tone: .tertiary)
                Segmented(ShareLimits.presets.map { ($0, ShareLimits.text($0)) }, selection: $remote.shareTTL, label: L.s("m4b.share.ttl"), id: "remote-share-ttl")
                KitButton(L.s("m4b.share.create"), icon: .plus, variant: .primary, disabled: !remote.desk.idle || remote.pickedPanes.isEmpty, id: "remote-share-create") { remote.askShare() }
            }
            .padding(.vertical, Space.sm)
        }
    }
}

struct RelayBlock: View {
    @Bindable var remote: RemoteModel

    var body: some View {
        let relay = remote.relayState
        let idle = remote.desk.idle
        SetupNoteLine(desk: remote.desk)
        SettingsRow(L.s("m4b.relay.state"), detail: L.s("m4b.relay.hint")) {
            Chip(L.s(relay.key), icon: SetupIcon.of(relay.status), tone: relay.status == .idle ? .tertiary : .status(relay.status))
        }
        if let url = relay.url { ValueRow(title: L.s("m4b.relay.url"), value: url) }
        if let account = relay.account { ValueRow(title: L.s("m4b.relay.account"), value: account) }
        ForEach([relay.error, relay.warning].compactMap { $0 }, id: \.self) { code in
            InlineNote(L.f("m4.remote.failed", code), tone: .status(.error), icon: .error)
        }
        if remote.relayWorking {
            KitButton(L.s("action.cancel"), icon: .stop, id: "remote-relay-cancel") { Task { await remote.cancelRelay() } }
                .padding(.vertical, Space.sm)
        } else if relay.ready {
            FlowRow {
                KitButton(L.s("m4b.relay.off"), icon: .stop, variant: .danger, disabled: !idle, id: "remote-relay-off") { remote.ask(.relayOff) }
                if relay.account != nil {
                    KitButton(L.s("m4b.relay.deleteWorker"), icon: .trash, variant: .danger, disabled: !idle, id: "remote-relay-delete") { Task { await remote.deleteWorker() } }
                }
                if relay.update {
                    KitButton(L.s("m4b.relay.update"), icon: .refresh, disabled: !idle, id: "remote-relay-update") { Task { await remote.updateRelay() } }
                }
            }
            .padding(.vertical, Space.sm)
        } else if !remote.relayAccounts.isEmpty {
            SetupHint(L.s("m4b.relay.pick"))
            FlowRow {
                ForEach(remote.relayAccounts) { a in
                    KitButton(a.name, variant: .primary, disabled: !idle, id: "remote-relay-account-\(a.id)") { Task { await remote.deployRelay(a.id) } }
                }
            }
            .padding(.vertical, Space.sm)
        } else {
            FlowRow {
                KitButton(L.s("m4b.relay.on"), icon: .globe, variant: .primary, disabled: !idle, id: "remote-relay-on") { remote.ask(.relayQuick) }
                KitButton(L.s("m4b.relay.clip"), icon: .copy, disabled: !idle, id: "remote-relay-clip") { remote.ask(.relayClipboard) }
            }
            .padding(.vertical, Space.sm)
            SetupHint(L.s("m4b.relay.tokenHelp"))
            HStack(spacing: Space.md) {
                KitSecretField(L.s("m4b.relay.tokenHint"), text: $remote.relayToken, id: "remote-relay-token") { remote.askRelayToken() }
                KitButton(L.s("m4b.relay.token"), icon: .secret, disabled: !idle, id: "remote-relay-token-use") { remote.askRelayToken() }
            }
        }
    }
}

struct ApkBlock: View {
    let remote: RemoteModel

    var body: some View {
        let list = remote.builtApks
        SetupNoteLine(desk: remote.desk)
        SetupHint(L.s("m4b.apk.hint"))
        if list.isEmpty { SetupHint(L.s("m4b.apk.empty")) }
        ForEach(list) { a in
            SettingsRow(a.name, detail: a.file) {
                KitButton(L.s("m4b.apk.send"), icon: .send, disabled: !remote.desk.idle || remote.statusJSON?["running"]?.bool != true, id: "remote-apk-send-\(a.id)") { remote.ask(.sendApk(id: a.id, name: a.name)) }
                    .accessibilityLabel("\(L.s("m4b.apk.send")), \(a.name)")
            }
        }
        KitButton(L.s("m4b.apk.refresh"), icon: .refresh, variant: .ghost, id: "remote-apk-refresh") { Task { await remote.reloadApks() } }
            .padding(.vertical, Space.sm)
    }
}

struct InstallBlock: View {
    let remote: RemoteModel

    var body: some View {
        let apk = remote.installState
        SetupNoteLine(desk: remote.desk)
        ValueRow(title: L.s("m4b.install.file"), value: apk.file ?? L.s("m4b.install.none"))
        if !apk.version.isEmpty { ValueRow(title: L.s("m4b.install.version"), value: apk.version) }
        if let source = apk.source { ValueRow(title: L.s("m4b.install.source"), value: L.s("m4b.install.src.\(source)")) }
        if apk.missing { InlineNote(L.s("m4b.install.missing"), tone: .status(.waiting), icon: .waiting).padding(.vertical, Space.sm) }
        if !apk.running { SetupHint(L.s("m4b.install.needOn")) }
        if let live = remote.installLive {
            ClockReader { now in
                if live.exp > now.timeIntervalSince1970 { page(live, left: Int(live.exp - now.timeIntervalSince1970)) }
            }
        }
        buttons(apk)
    }

    private func page(_ live: InstallLive, left: Int) -> some View {
        VStack(spacing: Space.md) {
            KitQR(live.links[0], name: "phone-apk", fixedContrast: true)
                .accessibilityElement(children: .ignore)
                .accessibilityLabel(L.s("m4b.install.alt"))
            KitText(L.s("m4b.install.scan"), .small, tone: .secondary, lines: 3)
            ForEach(live.links, id: \.self) { link in
                Text(verbatim: link).font(TypeStyle.monoSmall.font).textSelection(.enabled)
            }
            Chip(L.f("m4b.install.left", SetupText.clock(left)), icon: .waiting, tone: .status(.waiting))
        }
        .frame(maxWidth: .infinity)
        .padding(.vertical, Space.lg)
    }

    private func buttons(_ apk: InstallState) -> some View {
        let idle = remote.desk.idle
        return FlowRow {
            if remote.installLive != nil {
                KitButton(L.s("m4b.install.stop"), icon: .stop, variant: .danger, id: "remote-install-stop") { Task { await remote.stopInstall() } }
            } else {
                KitButton(L.s("m4b.install.start"), icon: .phone, variant: .primary, disabled: !idle || apk.name == nil || !apk.running, id: "remote-install-start") { Task { await remote.startInstall() } }
            }
            KitButton(L.s("m4b.install.pick"), icon: .folder, disabled: !idle, id: "remote-install-pick") { Task { await remote.pickInstallApk() } }
            if apk.source == "custom" || apk.missing {
                KitButton(L.s("m4b.install.clear"), variant: .ghost, disabled: !idle, id: "remote-install-clear") { Task { await remote.clearInstallApk() } }
            }
        }
        .padding(.vertical, Space.sm)
    }
}
