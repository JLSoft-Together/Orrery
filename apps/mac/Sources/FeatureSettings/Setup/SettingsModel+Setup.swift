import AppKit
import Foundation
import OrreryBridge
import OrreryUI

public struct SetupDoors {
    public var open: @MainActor (URL) -> Void = { NSWorkspace.shared.open($0) }
    public var pickFolder: @MainActor (_ prompt: String, _ done: @escaping @MainActor (String?) -> Void) -> Void = { prompt, done in
        let panel = NSOpenPanel()
        panel.canChooseDirectories = true
        panel.canChooseFiles = false
        panel.allowsMultipleSelection = false
        panel.prompt = prompt
        panel.begin { result in
            let path = result == .OK ? panel.url?.path : nil
            Task { @MainActor in done(path) }
        }
    }

    public init() {}
}

extension SettingsModel {
    func wireSetup() {
        channels.intake["ccm:telegram-state"] = { [weak telegram] v in telegram?.intake(v) ?? TelePairing.scrub(v) }
        channels.intake["ccm:remote-guest"] = { GuestLink.scrub($0) }
    }

    func attachSetup(_ hub: ChannelHub?) {
        for desk in [accounts.desk, github.desk, telegram.desk, remote.desk] { desk.hub = hub }
        remote.pairing.hub = hub
        hub?.listen { [weak self] event in
            guard let self, let hub, self.hub === hub else { return }
            self.accounts.handle(event)
            self.telegram.handle(event)
            self.remote.handle(event)
        }
    }

    func enterSetup(_ page: SettingsPage) {
        if page == .connect { telegram.enter() }
    }

    func leaveSetup(_ page: SettingsPage) {
        switch page {
        case .agents: accounts.leave()
        case .connect:
            github.leave()
            telegram.leave()
            remote.leave()
        default: break
        }
    }

    public func dropAsks() -> Bool {
        guard remote.asking != nil || telegram.asking != nil || accounts.removing != nil else { return false }
        remote.dropAsk()
        telegram.dropAsk()
        accounts.dropRemove()
        return true
    }

    func openLink(_ raw: String) {
        if let url = URL(string: raw) { doors.open(url) }
    }

    func pickRouteFolder() {
        doors.pickFolder(L.s("m4.tele.route.pick")) { [weak self] path in
            if let path { self?.telegram.choose(project: path) }
        }
    }
}
