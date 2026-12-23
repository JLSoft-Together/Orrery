import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum PairEnd: Sendable, Equatable {
    case expired, tries, failed

    public var key: String {
        switch self {
        case .expired: "m4.remote.qr.expired"
        case .tries: "m4.remote.qr.tries"
        case .failed: "m4.remote.qr.failed"
        }
    }
}

public enum PairPhase: Sendable, Equatable {
    case idle, starting
    case showing(qr: String)
    case linking
    case paired(String)
    case ended(PairEnd)
}

@MainActor
@Observable
public final class PhonePairing {
    static let start = "ccm:remote-pair-start"
    static let cancel = "ccm:remote-pair-cancel"
    static let status = "ccm:remote-status"
    static let linkSeconds: Double = 60

    public private(set) var phase: PairPhase = .idle
    public private(set) var left = 0
    public private(set) var relayOn = false
    @ObservationIgnored var hub: ChannelHub?
    @ObservationIgnored var now: () -> Date = { Date() }
    @ObservationIgnored private var ticket = 0
    @ObservationIgnored private var deadline: Double = 0
    @ObservationIgnored private var known: Set<String> = []
    @ObservationIgnored private var queue: Task<Void, Never>?
    @ObservationIgnored private var ticker: Task<Void, Never>?

    init() {}

    public var running: Bool {
        switch phase {
        case .starting, .showing, .linking: true
        case .idle, .paired, .ended: false
        }
    }

    private var seconds: Double { now().timeIntervalSince1970 }

    static func keys(_ status: JSONValue?) -> [String: String] {
        var out: [String: String] = [:]
        for d in status?["devices"]?.array ?? [] {
            guard let id = d["deviceId"]?.string else { continue }
            out["\(id)|\(d["pairedAt"]?.number ?? 0)"] = PairedDevice.list(.object(["devices": .array([d])])).first?.name ?? id
        }
        return out
    }

    private func enqueue(_ work: @escaping @MainActor () async -> Void) {
        let before = queue
        queue = Task {
            await before?.value
            await work()
        }
    }

    func settle() async { await queue?.value }

    public func begin(from status: JSONValue?, role: PhoneRole = .full) {
        guard !running else { return }
        ticket += 1
        let mine = ticket
        known = Set(Self.keys(status).keys)
        phase = .starting
        enqueue { [weak self] in await self?.open(mine, role) }
    }

    private func open(_ mine: Int, _ role: PhoneRole) async {
        guard mine == ticket else { return }
        let reply = await hub?.call(Self.start, [.object(["role": .string(role.rawValue)])]) ?? .failure(.offline)
        guard case .success(let v) = reply, let qr = v["qr"]?.string, !qr.isEmpty, let exp = v["exp"]?.number else {
            if mine == ticket { finish(.ended(.failed)) }
            if case .success(let v) = reply, v != .null { await closeSlot() }
            return
        }
        guard mine == ticket else {
            await closeSlot()
            return
        }
        relayOn = v["relay"]?.bool ?? false
        deadline = exp
        left = remaining
        guard left > 0 else {
            finish(.ended(.expired))
            await closeSlot()
            return
        }
        phase = .showing(qr: qr)
        ticker?.cancel()
        ticker = KitTimer.every({ .seconds(1) }) { [weak self] in self?.tick() ?? false }
    }

    private var remaining: Int { max(0, Int((deadline - seconds).rounded(.up))) }

    private func closeSlot() async {
        _ = await hub?.call(Self.cancel, [])
    }

    private func finish(_ next: PairPhase) {
        phase = next
        left = 0
        ticker?.cancel()
        ticker = nil
    }

    @discardableResult
    func tick() -> Bool {
        guard phase != .starting, running else { return false }
        left = remaining
        guard left == 0 else { return true }
        finish(.ended(.expired))
        enqueue { [weak self] in await self?.closeSlot() }
        return false
    }

    public func stop() {
        let open = phase != .starting && running
        ticket += 1
        finish(.idle)
        if open { enqueue { [weak self] in await self?.closeSlot() } }
    }

    func seen(_ status: JSONValue) {
        guard phase != .starting, running else { return }
        if let fresh = Self.keys(status).first(where: { !known.contains($0.key) }) {
            finish(.paired(fresh.value))
            return
        }
        guard case .showing = phase, status["pairing"]?.object == nil else { return }
        let mine = ticket
        Task { [weak self] in await self?.verify(mine) }
    }

    private func verify(_ mine: Int) async {
        guard case .success(let v)? = await hub?.call(Self.status, []) else { return }
        guard mine == ticket, case .showing = phase else { return }
        if let fresh = Self.keys(v).first(where: { !known.contains($0.key) }) {
            finish(.paired(fresh.value))
        } else if v["pairing"]?.object != nil {
            return
        } else if v["pairEnded"]?.string == "tries" {
            finish(.ended(.tries))
        } else if v["enabled"]?.bool == false || v["running"]?.bool == false {
            finish(.ended(.failed))
        } else {
            phase = .linking
            deadline = min(deadline, seconds + Self.linkSeconds)
            left = remaining
        }
    }
}
