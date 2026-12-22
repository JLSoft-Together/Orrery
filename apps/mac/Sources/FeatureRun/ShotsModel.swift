import AppKit
import Foundation
import Observation
import OrreryBridge
import OrreryUI

@MainActor
@Observable
public final class ShotsModel {
    public static let maxDevices = 3

    public private(set) var devices: Load<[RunDevice]> = .idle
    public private(set) var selected: [String] = []
    public var variant = ShotVariant.current
    public private(set) var shots: [String: Shot] = [:]
    public private(set) var stuck: [String] = []
    public private(set) var busy: ShotBusy?
    public private(set) var running = false
    public private(set) var note: String?
    public private(set) var copied: String?
    public var ask: ShotAsk?
    public var shown: String?
    public let buildName: String?
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private let root: String
    @ObservationIgnored private let configId: String?
    @ObservationIgnored let base: URL
    @ObservationIgnored var settle: Duration = .seconds(2)
    @ObservationIgnored var buildSettle: Duration = .seconds(3)
    @ObservationIgnored var write: @MainActor (NSImage) -> Bool = { NSPasteboard.general.clearContents(); return NSPasteboard.general.writeObjects([$0]) }
    @ObservationIgnored private(set) var closed = false
    @ObservationIgnored private var listener: UUID?
    @ObservationIgnored private var session: String?
    @ObservationIgnored private var outcomes: [String: ShotBuilt] = [:]
    @ObservationIgnored private var waiting: CheckedContinuation<ShotBuilt?, Never>?

    public init(hub: ChannelHub, root: String, config: RunConfig?, base: URL = FileManager.default.temporaryDirectory) {
        self.hub = hub
        self.root = root
        self.base = base
        let buildable = config.flatMap { ["android", "flutter"].contains($0.type) ? $0 : nil }
        configId = buildable?.id
        buildName = buildable?.name
    }

    public var ready: Bool { !running && (1...Self.maxDevices).contains(selected.count) }

    public func name(_ id: String) -> String { devices.value?.first { $0.id == id }?.name ?? id }

    public func load() async {
        guard !running else { return }
        _ = await hub.call("ccm:dev-variant", [.object(["op": .string("sweep")])])
        devices = .loading
        let reply = await hub.call("ccm:run-devices", [])
        guard !closed else { return }
        devices = Load.from(reply) { RunDTO.parseDevices($0).filter { $0.platform == "android" && $0.state == "ready" } }
        let live = (devices.value ?? []).map(\.id)
        selected.removeAll { !live.contains($0) }
        if selected.isEmpty { selected = Array(live.prefix(Self.maxDevices)) }
    }

    public func toggle(_ id: String) {
        guard !running else { return }
        if let at = selected.firstIndex(of: id) {
            selected.remove(at: at)
        } else {
            selected.append(id)
        }
    }

    public func capture() async {
        guard !running else { return }
        guard (1...Self.maxDevices).contains(selected.count) else {
            note = RunText.t("run.shots.pick", ["max": "\(Self.maxDevices)"])
            return
        }
        if variant != .current {
            ask = .capture(selected)
        } else {
            await run(selected) { await self.shoot($0) }
        }
    }

    public func askBuild() {
        guard ready, buildName != nil else { return }
        ask = .build(selected)
    }

    public func confirm() async {
        let what = ask
        ask = nil
        switch what {
        case .capture(let ids): await run(ids) { await self.shoot($0) }
        case .build(let ids): await run(ids) { await self.build($0) }
        case nil: break
        }
    }

    public func close() {
        closed = true
        ask = nil
        if let session {
            let hub = hub
            Task { _ = await hub.call("ccm:run-stop", [.string(session)]) }
        }
        session = nil
        resume(nil)
        unlisten()
    }

    public func copy(_ id: String) {
        guard case .done(let url) = shots[id], let image = NSImage(contentsOf: url), write(image) else {
            note = L.s("run.shots.copyFailed")
            return
        }
        copied = id
        note = L.s("devtools.capture.copied")
    }

    public func path(_ id: String) -> String? {
        if case .done(let url) = shots[id] { return url.path }
        return nil
    }

    private func run(_ ids: [String], _ work: ([String]) async -> Void) async {
        guard !running, !closed, !ids.isEmpty else { return }
        running = true
        shots = [:]
        stuck = []
        shown = nil
        note = nil
        copied = nil
        await work(ids)
        busy = nil
        running = false
    }

    private func shoot(_ ids: [String]) async {
        for id in ids {
            if closed { return }
            busy = .capturing(id)
            await shootOne(id)
        }
        if !stuck.isEmpty {
            note = RunText.t("run.shots.restoreNote", ["names": stuck.map(name).joined(separator: ", ")])
        } else {
            summary(shots.count)
        }
    }

    private func summary(_ total: Int) {
        let done = shots.values.filter { if case .done = $0 { true } else { false } }.count
        note = RunText.t("run.shots.summary", ["done": "\(done)", "total": "\(total)"])
    }

    private func shootOne(_ id: String) async {
        if let apply = variant.applyArgs(id) {
            let reply = await hub.call("ccm:dev-variant", [apply])
            if closed { return await restore(id) }
            if !ShotErrors.ok(reply) {
                shots[id] = .failed(ShotErrors.variant(reply))
                if case .success(let v) = reply, ShotErrors.changedNothing(v) { return }
                return await restore(id)
            }
            try? await Task.sleep(for: settle)
            if closed { return await restore(id) }
        }
        let reply = await hub.call("ccm:dev-screencap", [.string(id)])
        if !closed { shots[id] = keep(reply, id) }
        if variant != .current { await restore(id) }
    }

    private func restore(_ id: String) async {
        let reply = await hub.call("ccm:dev-variant", [ShotVariant.restoreArgs(id)])
        if !ShotErrors.ok(reply) { stuck.append(id) }
    }

    private func keep(_ reply: Result<JSONValue, ChannelError>, _ id: String) -> Shot {
        guard case .success(let v) = reply, v["ok"]?.bool == true else { return .failed(ShotErrors.variant(reply)) }
        guard let data = v["png"]?.string.flatMap(DeviceRecordModel.imageData), let url = ShotStore.write(data, device: id, base: base) else { return .failed(L.s("run.shots.badImage")) }
        return .done(url)
    }

    private func build(_ ids: [String]) async {
        guard let configId, let first = ids.first else { return }
        busy = .building
        listen()
        defer { unlisten() }
        let args: JSONValue = .object(["root": .string(root), "configId": .string(configId), "deviceId": .string(first), "buildOnly": .bool(true)])
        let reply = await hub.call("ccm:run-start", [args])
        guard case .success(let v) = reply, v["ok"]?.bool == true, let id = v["sessionId"]?.string else {
            let code: String = switch reply {
            case .success(let v): v["error"]?["code"]?.string ?? v["error"]?.string ?? "unknown"
            case .failure(let e): e.detail
            }
            return buildFailed(code)
        }
        if closed {
            _ = await hub.call("ccm:run-stop", [.string(id)])
            return
        }
        session = id
        let built = await wait(id)
        session = nil
        guard let built, !closed else { return }
        if let failure = built.failure { return buildFailed(failure) }
        var installed: [String] = []
        for serial in ids {
            if closed { return }
            busy = .installing(serial)
            let install = await hub.call("ccm:dev-install", [.string(serial), .string(built.apk)])
            if closed { return }
            guard ShotErrors.ok(install) else {
                shots[serial] = .failed(ShotErrors.install(install))
                continue
            }
            let opened = await hub.call("ccm:dev-open-app", [.string(serial), .string(built.package)])
            if ShotErrors.ok(opened) {
                installed.append(serial)
            } else {
                shots[serial] = .failed(ShotErrors.install(opened))
            }
        }
        if closed { return }
        guard !installed.isEmpty else { return summary(ids.count) }
        busy = .opening
        try? await Task.sleep(for: buildSettle)
        await shoot(installed)
    }

    private func buildFailed(_ code: String) {
        note = RunText.t("run.shots.build.failed", ["code": code])
    }

    private func wait(_ id: String) async -> ShotBuilt? {
        if let done = outcomes[id] { return done }
        return await withCheckedContinuation { waiting = $0 }
    }

    private func resume(_ built: ShotBuilt?) {
        let next = waiting
        waiting = nil
        next?.resume(returning: built)
    }

    private func listen() {
        outcomes = [:]
        listener = hub.listen { [weak self] ev in
            guard let self, ev.name == "ccm:run-event", let found = ShotBuilt.outcome(ev.payload) else { return }
            outcomes[found.session] = found.built
            if found.session == session { resume(found.built) }
        }
    }

    private func unlisten() {
        if let listener { hub.unlisten(listener) }
        listener = nil
    }
}
