import Foundation
import Observation
import OrreryBridge
import OrreryUI

public struct CheckedApp: Equatable, Sendable, Identifiable {
    public var name: String
    public var dir: String
    public var rows: [RunInfo]
    public var id: String { dir }
}

@MainActor
@Observable
public final class ReleaseCheckModel {
    public let root: String
    public private(set) var apps: Load<[CheckedApp]> = .idle
    public private(set) var error: String?
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var generation = 0

    public init(hub: ChannelHub, root: String) {
        self.hub = hub
        self.root = root
    }

    static func parse(_ v: JSONValue) -> [CheckedApp] {
        v.objects("apps").map { app in
            let dir = app.text("dir")
            let rows = app.objects("findings").enumerated().map { i, f -> RunInfo in
                let status = ["ok", "warn", "fail"].contains(f.text("status")) ? f.text("status") : "unknown"
                var place = f.opt("file") ?? ""
                if !place.isEmpty, let line = f.optNum("line") { place += ":\(Int(line))" }
                let section = HostL10n.t("releaseCheck.section.\(f.text("section"))")
                return RunInfo(
                    id: "\(dir):\(i)", title: HostL10n.t("releaseCheck.rule.\(f.text("rule")).title"),
                    detail: HostL10n.t("releaseCheck.rule.\(f.text("rule")).\(f.text("detail"))", BuildFormat.params(f["params"])),
                    meta: [section, place].filter { !$0.isEmpty }.joined(separator: " | "),
                    look: BuildFormat.look(status), status: HostL10n.t("releaseCheck.status.\(status)")
                )
            }
            return CheckedApp(name: app.opt("name") ?? "app", dir: dir, rows: rows)
        }
    }

    public func count(_ look: RunInfo.Look) -> Int {
        (apps.value ?? []).flatMap(\.rows).filter { $0.look == look }.count
    }

    public func run() async {
        generation += 1
        let mine = generation
        apps = .loading
        error = nil
        let r = await hub.call("ccm:release-check", [.string(root)])
        guard mine == generation else { return }
        switch r {
        case .success(let v) where v.flag("ok"):
            apps = .ready(Self.parse(v))
        case .success(let v):
            error = HostL10n.t("releaseCheck.error.\(v.opt("error") ?? "read-failed")")
            apps = .ready([])
        case .failure(let e):
            apps = .failed(e)
        }
    }
}

public struct ReleaseApp: Equatable, Sendable, Identifiable {
    public struct Built: Equatable, Sendable {
        public var name: String
        public var path: String
        public var kind: String
        public var size: Double?
        public var version: String
    }

    public var dir: String
    public var name: String
    public var version: String
    public var variants: [String]
    public var checks: [RunInfo]
    public var green: Bool
    public var built: Built?
    public var id: String { dir }
}

@MainActor
@Observable
public final class ReleaseBuildModel {
    public let root: String
    public private(set) var apps: Load<[ReleaseApp]> = .idle
    public private(set) var appIndex = 0
    public var variant = "release"
    public var pending: String?
    public private(set) var sessionId: String?
    public private(set) var starting = false
    public private(set) var state: String?
    public private(set) var lastLine = ""
    public internal(set) var error: String?
    public internal(set) var info: String?
    public var sendPending: ReleaseApp.Built?
    public internal(set) var sending = false
    @ObservationIgnored private var seen: [String: RunSession] = [:]
    @ObservationIgnored let hub: ChannelHub
    @ObservationIgnored private var generation = 0

    public init(hub: ChannelHub, root: String) {
        self.hub = hub
        self.root = root
    }

    public var app: ReleaseApp? {
        let all = apps.value ?? []
        return all.indices.contains(appIndex) ? all[appIndex] : nil
    }

    public var canBuild: Bool {
        guard let app, app.green, sessionId == nil, !starting else { return false }
        return variant == "release" || app.variants.contains(variant)
    }

    static func parsePlan(_ v: JSONValue) -> [ReleaseApp] {
        v.objects("apps").map { a in
            let checks = a.objects("rows").map { r -> RunInfo in
                let status = r.text("status") == "ok" || r.text("status") == "warn" ? r.text("status") : "fail"
                let label = status == "ok" ? "m5.rel.ok" : status == "warn" ? "m5.rel.warn" : "m5.rel.fail"
                return RunInfo(id: r.text("id"), title: r.text("id"), detail: r.text("detail"), look: BuildFormat.look(status), status: L.s(label))
            }
            return ReleaseApp(
                dir: a.text("dir"), name: a.opt("name") ?? "app", version: a.opt("version") ?? a["version"]?.text("name") ?? "",
                variants: a.strings("variants"), checks: checks, green: a.flag("green"), built: nil
            )
        }
    }

    static func attach(_ board: JSONValue, to apps: inout [ReleaseApp]) {
        for b in board.objects("apps") {
            guard let i = apps.firstIndex(where: { $0.dir == b.text("dir") }), let last = b["lastBuild"], let path = last.opt("path") else { continue }
            apps[i].built = ReleaseApp.Built(name: last.text("name"), path: path, kind: last.opt("kind") ?? "apk", size: last.optNum("fileSize"), version: last.text("versionName"))
        }
    }

    private static func failure(_ v: JSONValue) -> String {
        L.f("m5.rel.failed", v.opt("error") ?? v["error"]?.opt("code") ?? "failed")
    }

    public func load() async {
        generation += 1
        let mine = generation
        apps = .loading
        info = nil
        pending = nil
        sendPending = nil
        let plan = await hub.call("ccm:release-build-plan", [.string(root)])
        guard mine == generation else { return }
        switch plan {
        case .success(let v) where v.flag("ok"):
            var list = Self.parsePlan(v)
            if !list.isEmpty {
                let board = await hub.call("ccm:release-board", [.object(["root": .string(root)])])
                guard mine == generation else { return }
                if case .success(let b) = board { Self.attach(b, to: &list) }
            }
            appIndex = min(appIndex, max(list.count - 1, 0))
            apps = .ready(list)
            if !(app?.variants.contains(variant) ?? false) { variant = "release" }
        case .success(let v):
            apps = .failed(.failed(Self.failure(v)))
        case .failure(let e):
            apps = .failed(e)
        }
    }

    public func pickApp(_ index: Int) {
        guard sessionId == nil, !starting else { return }
        appIndex = index
        pending = nil
        info = nil
        if !(app?.variants.contains(variant) ?? false) { variant = "release" }
    }

    public func request(_ artifact: String) {
        guard canBuild else { error = L.s("m5.rel.notGreen"); return }
        error = nil
        pending = artifact
    }

    public func confirm() async {
        guard let artifact = pending else { return }
        pending = nil
        guard canBuild, let app else { error = L.s("m5.rel.notGreen"); return }
        starting = true
        error = nil
        state = nil
        lastLine = ""
        let r = await hub.call("ccm:release-build-start", [.object(["root": .string(root), "app": .string(app.dir), "variant": .string(variant), "artifact": .string(artifact)])])
        starting = false
        switch r {
        case .success(let v) where v.flag("ok"):
            sessionId = v.opt("sessionId")
            state = "building"
            if let early = sessionId.flatMap({ seen[$0] }) { apply(.session(early)) }
        case .success(let v):
            error = Self.failure(v)
            if v.opt("error") == "preflight" {
                await load()
                error = L.s("m5.rel.notGreen")
            }
        case .failure(let e):
            error = e.shown
        }
    }

    public func apply(_ event: RunEvent) {
        if case .session(let s) = event { seen[s.id] = s }
        guard let sid = sessionId else { return }
        switch event {
        case .log(let id, let lines) where id == sid:
            if let l = lines.last { lastLine = String(l.text.prefix(160)) }
        case .session(let s) where s.id == sid:
            state = s.state
            if s.runState?.isLive == false || s.state == "done" || s.state == "exited" {
                sessionId = nil
                if let f = s.failure { error = f.message }
                Task { await load() }
            }
        case .error(let id, let e) where id == sid:
            error = e.message
        default:
            break
        }
    }

    public func showInfo() async {
        guard let built = app?.built else { return }
        let mine = generation
        let r = await hub.call("ccm:release-build-info", [.object(["root": .string(root), "path": .string(built.path)])])
        guard mine == generation else { return }
        switch r {
        case .success(let v) where v.flag("ok"):
            let delta = v.optNum("delta").map { ($0 > 0 ? "+" : "") + BuildFormat.bytes($0) } ?? ""
            info = [BuildFormat.bytes(v.num("size")), BuildFormat.version(v), "SHA-256 \(v.text("sha256").prefix(16))", delta].filter { !$0.isEmpty }.joined(separator: " | ")
        case .success(let v):
            error = Self.failure(v)
        case .failure(let e):
            error = e.shown
        }
    }
}

@MainActor
@Observable
public final class EmulatorModel {
    public struct Item: Equatable, Sendable, Identifiable {
        public var id: String
        public var name: String
        public var source: String
    }

    public private(set) var items: Load<[Item]> = .idle
    public private(set) var note: String?
    public private(set) var error: String?
    public private(set) var launching: String?
    @ObservationIgnored public var onLaunched: () async -> Void = {}
    @ObservationIgnored private let hub: ChannelHub

    public init(hub: ChannelHub) {
        self.hub = hub
    }

    public func load() async {
        items = .loading
        items = Load.from(await hub.call("ccm:run-emulators", [])) { v in
            (v.array ?? []).filter { $0.object != nil }.map { Item(id: $0.text("id"), name: $0.opt("name") ?? $0.text("id"), source: $0.text("source")) }
        }
    }

    public func launch(_ item: Item) async {
        guard launching == nil else { return }
        launching = item.id
        note = nil
        error = nil
        let r = await hub.call("ccm:run-launch-emulator", [.string(item.id), .string(item.source)])
        launching = nil
        switch r {
        case .success(let v):
            if case .failure(let issue) = RunDTO.parseResult(v) {
                error = issue.message
            } else {
                note = L.f("m5.emu.started", item.name)
                await onLaunched()
            }
        case .failure(let e):
            error = e.shown
        }
    }
}
