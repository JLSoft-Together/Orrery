import Foundation
import Observation
import OrreryBridge
import OrreryUI

public struct SnapMeta: Sendable, Equatable, Identifiable {
    public var id: String
    public var at: Double
    public var bytes: Double
    public var roots: [String]
}

public struct SnapSchedule: Sendable, Equatable {
    public var freq = "off"
    public var telegram = false
    public var lastAt: Double?
    public var lastOk = true
    public var running = false
    public var paused = false
}

public struct SnapRow: Sendable, Equatable, Identifiable {
    public var path: String
    public var delta: Double
    public var before: Double
    public var after: Double
    public var state: String
    public var id: String { path }
}

public struct SnapCompare: Sendable, Equatable {
    public var id: String
    public var path: String
    public var covered: Bool
    public var rows: [SnapRow]
    public var top: [SnapRow]
}

@MainActor
@Observable
public final class SnapModel {
    public static let frequencies = ["off", "daily", "weekly"]

    public let hub: ChannelHub
    public private(set) var snaps: Load<[SnapMeta]> = .idle
    public private(set) var schedule: Load<SnapSchedule> = .idle
    public private(set) var compare: Load<SnapCompare> = .idle
    public private(set) var saving = false
    public private(set) var notice: ToolNotice?
    @ObservationIgnored private var listGeneration = 0
    @ObservationIgnored private var compareGeneration = 0

    public init(hub: ChannelHub) {
        self.hub = hub
    }

    public func load() async {
        listGeneration += 1
        let mine = listGeneration
        if snaps.value == nil { snaps = .loading }
        if schedule.value == nil { schedule = .loading }
        async let s = hub.call("ccm:diskmap-schedule-get", [])
        async let l = hub.call("ccm:diskmap-snap-list", [])
        let (plan, list) = await (s, l)
        guard mine == listGeneration else { return }
        schedule = Load.from(plan, Self.parseSchedule)
        snaps = Load.from(list, Self.parseList)
    }

    public func setFrequency(_ freq: String) async {
        await save(["freq": .string(freq)])
    }

    public func setTelegram(_ on: Bool) async {
        await save(["telegram": .bool(on)])
    }

    private func save(_ patch: [String: JSONValue]) async {
        guard !saving, schedule.value != nil else { return }
        saving = true
        notice = nil
        let reply = await hub.call("ccm:diskmap-schedule-set", [.object(patch)])
        saving = false
        switch reply {
        case .success(let v) where v.object != nil: schedule = .ready(Self.parseSchedule(v))
        case .success: notice = .code("failed")
        case .failure(let e): notice = .channel(e)
        }
    }

    public func open(_ id: String, path: String = "") async {
        compareGeneration += 1
        let mine = compareGeneration
        compare = .loading
        notice = nil
        let reply = await hub.call("ccm:diskmap-snap-compare", [.object(["id": .string(id), "path": path.isEmpty ? .null : .string(path)])])
        guard mine == compareGeneration else { return }
        switch reply {
        case .failure(let e): compare = .failed(e)
        case .success(let v):
            guard v.object != nil else {
                compare = .idle
                notice = .warning(L.s("m6.snap.noCompare"))
                return
            }
            compare = .ready(Self.parseCompare(v, id: id))
        }
    }

    public func closeCompare() {
        compareGeneration += 1
        compare = .idle
    }

    func handle(_ ev: ChannelEvent) {
        if ev.name == "ccm:diskmap-schedule" {
            schedule = .ready(Self.parseSchedule(ev.payload))
        } else if ev.name == "ccm:diskmap-snap-new", snaps.value != nil {
            Task { await load() }
        }
    }

    static func parseSchedule(_ v: JSONValue) -> SnapSchedule {
        SnapSchedule(
            freq: v["freq"]?.string ?? "off", telegram: ToolParse.flag(v["telegram"]), lastAt: v["last"]?["at"]?.number,
            lastOk: v["last"]?["ok"]?.bool ?? true, running: ToolParse.flag(v["running"]), paused: ToolParse.flag(v["paused"])
        )
    }

    static func parseList(_ v: JSONValue) -> [SnapMeta] {
        ToolParse.list(v).compactMap { s in
            s["id"]?.string.map { SnapMeta(id: $0, at: ToolParse.num(s["at"]), bytes: ToolParse.num(s["bytes"]), roots: ToolParse.list(s["roots"]).compactMap(\.string)) }
        }
        .sorted { $0.at > $1.at }
    }

    static func parseRows(_ v: JSONValue?) -> [SnapRow] {
        ToolParse.list(v).compactMap { r in
            r["path"]?.string.map {
                SnapRow(path: $0, delta: ToolParse.num(r["delta"]), before: ToolParse.num(r["before"]), after: ToolParse.num(r["after"]), state: r["state"]?.string ?? "same")
            }
        }
    }

    static func parseCompare(_ v: JSONValue, id: String) -> SnapCompare {
        SnapCompare(id: id, path: ToolParse.str(v["path"]), covered: ToolParse.flag(v["covered"]), rows: parseRows(v["rows"]), top: parseRows(v["top"]))
    }

    static func deltaText(_ d: Double) -> String {
        (d >= 0 ? "+" : "-") + DiskFormat.size(abs(d))
    }
}
