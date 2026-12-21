import Foundation
import Observation
import OrreryBridge

struct PerfSample: Equatable, Identifiable {
    var id: String
    var at: Double
    var kind: String
    var jankyPct: Double?
    var p90: Double?
    var totalPss: Double?
    var coldMs: Double?
    var launchState: String?
}

@MainActor
@Observable
public final class DevicePerfModel {
    enum Pending: Equatable {
        case reset, clear
    }

    let id: String
    let label: String
    @ObservationIgnored let hub: ChannelHub
    @ObservationIgnored let defaults: UserDefaults
    @ObservationIgnored private var gen = 0
    var state: ToolLoad<[PerfSample]> = .idle
    public var pkg: String
    public private(set) var working: String?
    public private(set) var actionError: String?
    public private(set) var resetAt: Double?
    var pending: Pending?

    public init(id: String, label: String, hub: ChannelHub, defaults: UserDefaults = .standard) {
        self.id = id
        self.label = label
        self.hub = hub
        self.defaults = defaults
        pkg = PkgRule.remembered(defaults)
    }

    public var pkgReady: Bool { PkgRule.isValid(pkg) }
    public var busy: Bool { working != nil }

    public func load() async {
        guard pkgReady else { return }
        gen += 1
        let g = gen
        state = .loading
        actionError = nil
        PkgRule.remember(pkg, defaults)
        let r = DeviceToolCall.outcome(await hub.call("ccm:perf-history", [.string(pkg)]))
        guard g == gen else { return }
        switch r {
        case .failure(let f): state = .failed(f.text)
        case .success(let v): state = .ready(Self.samples(v))
        }
    }

    public func measure() async {
        await sample("ccm:perf-measure", "measure")
    }

    public func cold() async {
        await sample("ccm:perf-cold", "cold")
    }

    func confirm() async {
        guard let p = pending else { return }
        pending = nil
        switch p {
        case .reset: await reset()
        case .clear: await clear()
        }
    }

    private func sample(_ channel: String, _ tag: String) async {
        guard pkgReady, working == nil else { return }
        working = tag
        actionError = nil
        gen += 1
        let g = gen
        let r = DeviceToolCall.outcome(await hub.call(channel, [.string(id), .string(pkg), .string(label)]))
        working = nil
        guard g == gen else { return }
        switch r {
        case .failure(let f): actionError = f.text
        case .success(let v): state = .ready(Self.samples(v))
        }
    }

    private func reset() async {
        guard pkgReady, working == nil else { return }
        working = "reset"
        actionError = nil
        let r = DeviceToolCall.outcome(await hub.call("ccm:perf-reset", [.string(id), .string(pkg)]))
        working = nil
        switch r {
        case .failure(let f): actionError = f.text
        case .success(let v): resetAt = v.optNum("at")
        }
    }

    private func clear() async {
        guard pkgReady, working == nil else { return }
        working = "clear"
        actionError = nil
        gen += 1
        let g = gen
        let r = DeviceToolCall.outcome(await hub.call("ccm:perf-clear", [.string(pkg)]))
        working = nil
        guard g == gen else { return }
        switch r {
        case .failure(let f): actionError = f.text
        case .success(let v): state = .ready(Self.samples(v))
        }
    }

    var trend: [Double] {
        (state.value ?? []).reversed().compactMap(\.totalPss)
    }

    static func samples(_ v: JSONValue) -> [PerfSample] {
        let list = v.objects("samples").map { s in
            PerfSample(
                id: s.text("id"), at: s.num("at"), kind: s.text("kind"), jankyPct: s["frames"]?.optNum("jankyPct"), p90: s["frames"]?.optNum("p90"),
                totalPss: s["memory"]?.optNum("totalPss"), coldMs: s["coldStart"]?.optNum("totalMs"), launchState: s["coldStart"]?.opt("launchState")
            )
        }
        return list.sorted { $0.at > $1.at }
    }
}
