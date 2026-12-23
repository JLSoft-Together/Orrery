import SwiftUI
import OrreryBridge
import OrreryUI

struct RemoteAccess: View {
    let remote: RemoteModel
    let store: SettingsChannelStore
    let flash: String?

    var body: some View {
        SetupGate(store: store, channel: "ccm:remote-guard", rows: 4) {
            SetupNoteLine(desk: remote.desk)
            let g = remote.guardState
            AccessLog(remote: remote, state: g).settingsFlash(flash == "remoteLog")
            AccessRules(remote: remote, state: g).settingsFlash(flash == "remoteTrust")
        }
    }
}

struct AccessLog: View {
    let remote: RemoteModel
    let state: GuardState

    var body: some View {
        let now = remote.now().timeIntervalSince1970
        VStack(alignment: .leading, spacing: 0) {
            if !state.blocked.isEmpty {
                SectionLabel(L.s("m4.remote.block.title"))
                ForEach(state.blocked) { b in
                    block(b, now)
                }
            }
            SectionLabel(L.s("m4.remote.log.title"))
            if state.log.isEmpty { SetupHint(L.s("m4.remote.log.empty")) }
            ForEach(state.log) { e in
                entry(e, now)
            }
            SetupHint(L.s("m4.remote.log.hint"))
        }
    }

    private func until(_ b: AccessBlock, _ now: Double) -> String {
        guard let u = b.until else { return L.s("m4.remote.block.forever") }
        guard u > now else { return L.s("m4.remote.block.ending") }
        return L.f("m4.remote.block.until", String(max(1, Int((u - now) / 60))))
    }

    private func block(_ b: AccessBlock, _ now: Double) -> some View {
        SettingsRow(b.key, detail: [L.s(GuardState.viaKey(b.source)), L.s(GuardState.whyKey(b.why)), String(b.count)].joined(separator: ", ")) {
            HStack(spacing: Space.sm) {
                Chip(L.s("m4.remote.log.result.blocked"), icon: .error, tone: .status(.error))
                KitText(until(b, now), .small, tone: .tertiary)
                KitButton(L.s("m4.remote.block.unblock"), disabled: !remote.desk.idle, id: "remote-unblock") { remote.ask(.unblock(b.key)) }
            }
        }
    }

    private func entry(_ e: AccessEntry, _ now: Double) -> some View {
        let who = e.n > 1 ? L.f("m4.remote.log.repeat", e.who, String(e.n)) : e.who
        let meta = [L.s(GuardState.viaKey(e.via)), e.ip, e.country ?? "", e.why.isEmpty ? "" : L.s(GuardState.whyKey(e.why))].filter { !$0.isEmpty }
        let age = GuardState.age(now, e.at)
        return SettingsRow(who, detail: meta.joined(separator: ", ")) {
            HStack(spacing: Space.sm) {
                Chip(L.s(e.resultKey), icon: SetupIcon.of(e.status), tone: e.status == .idle ? .tertiary : .status(e.status))
                KitText(age.n == 0 ? L.s(age.key) : L.f(age.key, String(age.n)), .small, tone: .tertiary)
                if let args = e.notMe {
                    KitButton(L.s("m4.remote.log.notMe"), icon: .shield, disabled: !remote.desk.idle, id: "remote-notme-\(e.id)") { remote.ask(.notMe(who: e.who, row: e.id, args: args)) }
                }
            }
        }
    }
}

struct AccessRules: View {
    @Bindable var remote: RemoteModel
    let state: GuardState

    var body: some View {
        let idle = remote.desk.idle
        VStack(alignment: .leading, spacing: 0) {
            SectionLabel(L.s("m4.remote.trust.title"))
            if state.trusted.isEmpty { SetupHint(L.s("m4.remote.trust.empty")) }
            ForEach(state.trusted, id: \.self) { cidr in
                SettingsRow(cidr) {
                    KitButton(L.s("m4.remote.trust.remove"), icon: .trash, disabled: !idle, id: "remote-untrust") { Task { await remote.untrust(cidr) } }
                        .accessibilityLabel("\(L.s("m4.remote.trust.remove")), \(cidr)")
                }
            }
            HStack(spacing: Space.md) {
                KitTextField(L.s("m4.remote.trust.hint"), text: $remote.trustText, id: "remote-trust-field", onSubmit: { remote.askTrust() })
                KitButton(L.s("m4.remote.trust.add"), icon: .plus, disabled: !idle, id: "remote-trust-add") { remote.askTrust() }
            }
            .padding(.vertical, Space.sm)
            SetupHint(L.s("m4.remote.trust.note"))
            SetupHead(L.s("m4.remote.manual.label"))
            HStack(spacing: Space.md) {
                KitTextField(L.s("m4.remote.manual.hint"), text: $remote.blockText, id: "remote-block-field", onSubmit: { remote.askBlock() })
                Segmented(BlockTTL.allCases.map { ($0, L.s($0.key)) }, selection: $remote.ttl, label: L.s("m4.remote.manual.label"), id: "remote-block-ttl")
                KitButton(L.s("m4.remote.manual.button"), icon: .shield, variant: .danger, disabled: !idle, id: "remote-block-add") { remote.askBlock() }
            }
            .padding(.vertical, Space.sm)
            SetupHint(L.s("m4.remote.manual.note"))
        }
    }
}
