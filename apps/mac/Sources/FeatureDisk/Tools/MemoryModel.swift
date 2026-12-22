import Foundation
import Observation
import OrreryBridge
import OrreryUI

public struct ProcRow: Sendable, Equatable, Identifiable {
    public var pid: Int
    public var start: String
    public var name: String
    public var ram: Double
    public var cpu: Double?
    public var tag: String?
    public var lock: String?
    public var id: String { "\(pid)@\(start)" }
}

public struct SysSample: Sendable, Equatable {
    public var cpu: Double?
    public var ram: Double?
    public var total: Double?
    public var used: Double?
    public var threads: Int?
}

@MainActor
@Observable
public final class MemoryModel {
    public static let rowLimit = 200
    public static let killLimit = 64

    public let hub: ChannelHub
    public private(set) var sample: Load<SysSample> = .idle
    public private(set) var procs: Load<[ProcRow]> = .idle
    public private(set) var picked: [String: ProcRow] = [:]
    public private(set) var killing = false
    public private(set) var notice: ToolNotice?
    @ObservationIgnored private var generation = 0

    public init(hub: ChannelHub) {
        self.hub = hub
    }

    public var pickedBytes: Double { picked.values.reduce(0) { $0 + $1.ram } }

    public func load() async {
        generation += 1
        let mine = generation
        if sample.value == nil { sample = .loading }
        if procs.value == nil { procs = .loading }
        async let s = hub.call("ccm:sys-sample", [])
        async let p = hub.call("ccm:diskram-snapshot", [])
        let (sys, snap) = await (s, p)
        guard mine == generation else { return }
        sample = Load.from(sys, Self.parseSample)
        switch snap {
        case .failure(let e): procs = .failed(e)
        case .success(let v):
            procs = ToolParse.flag(v["ok"]) ? .ready(Self.parseProcs(v)) : .failed(.failed(""))
            prune()
        }
    }

    private func prune() {
        let now = Set((procs.value ?? []).filter { $0.lock == nil }.map(\.id))
        let stale = picked.keys.filter { !now.contains($0) }
        guard !stale.isEmpty else { return }
        for k in stale { picked[k] = nil }
        notice = .listChanged
    }

    public func toggle(_ row: ProcRow) {
        guard !killing, row.lock == nil else { return }
        if picked.removeValue(forKey: row.id) == nil { picked[row.id] = row }
    }

    public func kill() async {
        guard !killing, !picked.isEmpty else { return }
        let now = (procs.value ?? []).filter { picked[$0.id] != nil && $0.lock == nil }
        guard now.count == picked.count else {
            prune()
            notice = .listChanged
            return
        }
        guard now.count <= Self.killLimit else {
            notice = .warning(L.f("m6.tooMany", Self.killLimit))
            return
        }
        killing = true
        notice = nil
        let targets: [JSONValue] = now.map { .object(["pid": .number(Double($0.pid)), "start": .string($0.start)]) }
        let reply = await hub.call("ccm:diskram-kill", [.object(["targets": .array(targets)])])
        killing = false
        switch reply {
        case .failure(let e): notice = .channel(e)
        case .success(let v):
            if ToolParse.flag(v["ok"]) {
                let killed = Int(ToolParse.num(v["killed"]))
                notice = killed == now.count ? .info(L.f("m6.mem.killed", killed)) : .warning(L.f("m6.mem.partial", killed, now.count - killed))
                picked = [:]
                await load()
            } else {
                let code = v["error"]?.string ?? "failed"
                if code == "cancelled" {
                    notice = .cancelled
                } else {
                    notice = .code(v["lock"]?.string.map { "locked:\($0)" } ?? code)
                    if code == "gone" { await load() }
                }
            }
        }
    }

    static func parseSample(_ v: JSONValue) -> SysSample {
        SysSample(cpu: v["cpu"]?.number, ram: v["ram"]?.number, total: v["totalBytes"]?.number, used: v["usedBytes"]?.number, threads: v["threads"]?.int)
    }

    static func parseProcs(_ v: JSONValue) -> [ProcRow] {
        Array(ToolParse.list(v["procs"]).compactMap { p -> ProcRow? in
            guard let pid = p["pid"]?.int else { return nil }
            return ProcRow(
                pid: pid, start: ToolParse.str(p["start"]), name: ToolParse.str(p["name"]), ram: ToolParse.num(p["ramBytes"]),
                cpu: p["cpu"]?.number, tag: p["tag"]?.string, lock: p["lock"]?.string
            )
        }.prefix(rowLimit))
    }
}
