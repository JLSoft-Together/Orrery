import Foundation
import Observation
import Darwin
import OrreryBridge
import OrreryUI

@MainActor
@Observable
public final class ShareState {
    public private(set) var on = false
    @ObservationIgnored var backend: (any ShareBackend)?

    public init() {}

    public func attach(_ backend: any ShareBackend) {
        self.backend = backend
        if on { _ = backend.set(true) } else { on = backend.isOn() }
    }

    public func set(_ value: Bool) {
        on = backend?.set(value) ?? value
    }

    public func toggle() { set(!on) }

    public func shown(_ text: String) -> String { on ? ShareMask.text(text) : text }

    public func shownName(_ text: String) -> String { on ? "•••" : text }
}

public struct CpuTicks: Equatable, Sendable {
    public var busy: UInt64
    public var total: UInt64

    public init(busy: UInt64, total: UInt64) {
        self.busy = busy
        self.total = total
    }
}

public enum SysSample {
    public static let warnAt = 85

    public static func percent(_ prev: CpuTicks?, _ next: CpuTicks) -> Int? {
        guard let prev, next.total > prev.total, next.busy >= prev.busy else { return nil }
        let pct = Double(next.busy - prev.busy) / Double(next.total - prev.total) * 100
        return min(100, max(0, Int(pct.rounded())))
    }

    public static func warn(_ pct: Int) -> Bool { pct >= warnAt }

    static func cpuTicks() -> CpuTicks? {
        var info = host_cpu_load_info_data_t()
        var count = mach_msg_type_number_t(MemoryLayout<host_cpu_load_info_data_t>.size / MemoryLayout<integer_t>.size)
        let kr = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) { host_statistics(mach_host_self(), HOST_CPU_LOAD_INFO, $0, &count) }
        }
        guard kr == KERN_SUCCESS else { return nil }
        let t = info.cpu_ticks
        let user = UInt64(t.0), system = UInt64(t.1), idle = UInt64(t.2), nice = UInt64(t.3)
        return CpuTicks(busy: user + system + nice, total: user + system + nice + idle)
    }
}

public enum InboxAnchor: Sendable, Equatable {
    case statusBar, titleBar
}

@MainActor
@Observable
public final class ShellChrome {
    public static let sysKey = "ccm.footerSys"
    public let share = ShareState()
    public let feeds = FooterFeeds()
    public private(set) var cpu: Int?
    public private(set) var threads = ProcessInfo.processInfo.activeProcessorCount
    public var statusOpen = false
    public var inboxOpen = false
    public var inboxAnchor: InboxAnchor = .statusBar
    public var quotaOpen: String?
    public var accountOpen: String?
    public private(set) var accounts: [AccountChipMenu] = []
    public private(set) var accountError: String?
    @ObservationIgnored var accountUse = AccountUse()
    @ObservationIgnored private var last: CpuTicks?
    @ObservationIgnored private let defaults: UserDefaults

    public static let shared = ShellChrome()

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
    }

    public func openInbox(anchor: InboxAnchor) {
        inboxAnchor = anchor
        inboxOpen = true
    }

    public func closeInbox() {
        inboxOpen = false
        inboxAnchor = .statusBar
    }

    public func toggleInbox(anchor: InboxAnchor) {
        if inboxOpen, inboxAnchor == anchor { closeInbox() } else { openInbox(anchor: anchor) }
    }

    public var sysEnabled: Bool { defaults.object(forKey: Self.sysKey) as? Bool ?? true }

    public func sample() {
        guard sysEnabled, let next = SysSample.cpuTicks() else { return }
        if let pct = SysSample.percent(last, next) { cpu = pct }
        last = next
    }

    public func loadAccounts(_ hub: ChannelHub) async {
        let reply = await hub.channels.call("ccm:accounts-list", [])
        guard case .success(let value) = reply else { return }
        accounts = AccountChips.menus(list: value).filter(\.visible)
    }

    public func pickAccount(_ hub: ChannelHub, provider: String, id: String) async {
        accountError = nil
        let reply = await hub.channels.call("ccm:accounts-pick", [.string(provider), .string(id)])
        if case .failure(let e) = reply { accountError = e.key }
        await loadAccounts(hub)
    }
}
