import Foundation
import OrreryBridge

@MainActor
@Observable
public final class FooterFeeds {
    public private(set) var phone: PhoneChipState?
    public private(set) var cli: [CliVersionRow] = []
    public private(set) var cliChecked = false
    public private(set) var cliChecking = false
    public var cliOpen = false
    public var sysOpen = false
    @ObservationIgnored private var lastCli: Date?

    public init() {}

    public var cliOutdated: [CliVersionRow] { cli.filter(\.outdated) }

    public func loadPhone(_ hub: ChannelHub) async {
        guard case .success(let status) = await hub.channels.call("ccm:remote-status", []) else { return }
        var blocks = JSONValue.array([])
        if status["enabled"] == .bool(true), case .success(let guardReply) = await hub.channels.call("ccm:remote-guard", [.object(["op": .string("get")])]),
           let list = guardReply["state"]?["blocked"] {
            blocks = list
        }
        phone = ChipCore.phone(status: status, blocks: blocks)
    }

    public func loadCli(_ hub: ChannelHub, force: Bool = false, now: Date = Date()) async {
        if !force, let lastCli, now.timeIntervalSince(lastCli) < 600 { return }
        guard !cliChecking else { return }
        cliChecking = true
        defer { cliChecking = false }
        guard case .success(let versions) = await hub.channels.call("ccm:cli-versions", []) else { return }
        lastCli = now
        cliChecked = true
        cli = ChipCore.cliRows(versions)
    }
}
