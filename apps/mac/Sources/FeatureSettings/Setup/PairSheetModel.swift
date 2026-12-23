import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum PairTab: String, Sendable, CaseIterable {
    case have, noApp

    public var key: String { self == .have ? "k1.pair.tabHave" : "k1.pair.tabNoApp" }
}

public enum PairBody: Sendable, Equatable {
    case loading
    case loadFailed(ChannelError)
    case enable
    case code
}

public enum AwayState: Sendable, Equatable {
    case on, busy, off
}

@MainActor
@Observable
public final class PairSheetModel {
    public private(set) var isOpen = false
    public private(set) var tab = PairTab.have
    public private(set) var role = PhoneRole.full
    public private(set) var enabling = false
    public private(set) var apkLoading = false
    public private(set) var apkFailed = false
    public var askingAway = false
    public var aboutOpen = false
    public private(set) var copied = false
    public let remote: RemoteModel
    @ObservationIgnored private var ticket = 0
    @ObservationIgnored private var ownsInstall = false
    @ObservationIgnored private var awayTicket = false

    init(remote: RemoteModel) {
        self.remote = remote
    }

    public var pairing: PhonePairing { remote.pairing }

    public var body: PairBody {
        switch remote.store.load(RemoteModel.status) {
        case .idle, .loading: .loading
        case .failed(let e): .loadFailed(e)
        case .ready(let v): v["enabled"]?.bool == true ? .code : .enable
        }
    }

    public var away: AwayState {
        if remote.relayState.ready || pairing.relayOn { return .on }
        return remote.relayWorking ? .busy : .off
    }

    public var accounts: [RelayAccount] { remote.relayAccounts }

    public var apkLink: String? { remote.installLive?.links.first }

    public func open() async {
        ticket += 1
        let mine = ticket
        isOpen = true
        reset()
        remote.desk.say(nil)
        await remote.store.fetch(RemoteModel.status)
        guard alive(mine) else { return }
        await remote.store.fetch(RemoteModel.relay)
        guard alive(mine) else { return }
        startCode()
    }

    private func reset() {
        tab = .have
        role = .full
        enabling = false
        apkLoading = false
        apkFailed = false
        askingAway = false
        aboutOpen = false
        copied = false
        ownsInstall = false
        awayTicket = false
    }

    private func alive(_ mine: Int) -> Bool { isOpen && mine == ticket }

    public func close() {
        guard isOpen else { return }
        isOpen = false
        ticket += 1
        askingAway = false
        pairing.stop()
        if ownsInstall {
            ownsInstall = false
            Task { await remote.stopInstall() }
        }
    }

    private func startCode() {
        guard isOpen, tab == .have, body == .code else { return }
        pairing.begin(from: remote.statusJSON, role: role)
    }

    public func newCode() {
        copied = false
        pairing.stop()
        startCode()
    }

    public func pick(_ next: PhoneRole) {
        guard next != role else { return }
        role = next
        newCode()
    }

    public func select(_ next: PairTab) async {
        guard next != tab else { return }
        tab = next
        if next == .noApp, apkLink == nil { await loadApk() }
        if next == .have, pairing.phase == .idle { startCode() }
    }

    public func loadApk() async {
        guard isOpen, !apkLoading else { return }
        let mine = ticket
        apkLoading = true
        apkFailed = false
        while !remote.desk.idle {
            await remote.desk.whenIdle()
            guard alive(mine) else { return }
        }
        let had = remote.installLive != nil
        await remote.startInstall()
        guard alive(mine) else {
            if !had, remote.installLive != nil { await remote.stopInstall() }
            return
        }
        apkLoading = false
        ownsInstall = !had && remote.installLive != nil
        apkFailed = remote.installLive == nil
    }

    public func enable() async {
        guard isOpen, !enabling else { return }
        let mine = ticket
        enabling = true
        await remote.enableNow()
        guard alive(mine) else { return }
        enabling = false
        startCode()
    }

    public func askAway() {
        guard remote.desk.idle else { return }
        askingAway = true
    }

    public func confirmAway() async {
        guard askingAway else { return }
        askingAway = false
        let mine = ticket
        awayTicket = true
        await remote.quickRelay()
        guard alive(mine) else { return }
        if remote.relayAccounts.count == 1 {
            await pickAccount(remote.relayAccounts[0].id)
        } else {
            finishAway()
        }
    }

    public func pickAccount(_ id: String) async {
        let mine = ticket
        awayTicket = true
        await remote.deployRelay(id)
        guard alive(mine) else { return }
        finishAway()
    }

    private func finishAway() {
        guard awayTicket, remote.relayState.ready else { return }
        awayTicket = false
        remote.desk.say(SetupNote("k1.pair.awayDone", ok: true))
        newCode()
    }

    public func copyLink() {
        guard case .showing(let qr) = pairing.phase else { return }
        remote.copy(qr)
        copied = true
    }
}
