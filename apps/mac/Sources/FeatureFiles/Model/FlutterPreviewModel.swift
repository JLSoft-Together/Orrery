import Foundation
import Observation
import OrreryBridge

public struct FlutterEntry: Sendable, Equatable, Identifiable {
    public var id: String
    public var file: String
    public var line: Int
    public var title: String
    public var skipped: String?

    static func parse(_ v: JSONValue?) -> [FlutterEntry] {
        (v?.array ?? []).compactMap { e in
            guard let id = e["id"]?.string else { return nil }
            let label = e["label"]?.string ?? ""
            return FlutterEntry(id: id, file: e["file"]?.string ?? "", line: e["line"]?.int ?? 0, title: label.isEmpty ? e["symbol"]?.string ?? id : label, skipped: e["skipped"]?.string)
        }
    }
}

public struct FlutterDevice: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String

    static func parse(_ v: JSONValue) -> [FlutterDevice] {
        (v.array ?? []).compactMap { d in
            guard let id = d["id"]?.string, d["state"]?.string.map({ $0 == "ready" }) ?? true else { return nil }
            return FlutterDevice(id: id, name: d["name"]?.string ?? id)
        }
    }
}

public enum FlutterPhase: Sendable, Equatable {
    case loading, notFlutter, ready
    case failed(String)
}

@MainActor
@Observable
public final class FlutterPreviewModel {
    public private(set) var phase = FlutterPhase.loading
    public private(set) var entries: [FlutterEntry] = []
    public private(set) var devices: [FlutterDevice] = []
    public private(set) var state = "idle"
    public private(set) var current: String?
    public private(set) var progress: String?
    public private(set) var errorCode: String?
    public private(set) var log: [String] = []
    public var deviceId: String?
    public var askStart = false

    public private(set) var projectRoot: String?

    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var token = 0
    @ObservationIgnored private var scanToken = 0
    @ObservationIgnored private var listener: UUID?
    @ObservationIgnored private var started = false
    @ObservationIgnored var scanDeadline: Duration = .seconds(30)
    @ObservationIgnored var startDeadline: Duration = .seconds(150)

    public init(hub: ChannelHub) {
        self.hub = hub
    }

    public var isLive: Bool { !["idle", "stopped", "failed"].contains(state) }
    public var canStart: Bool { phase == .ready && !isLive && deviceId != nil && projectRoot != nil }
    public var device: FlutterDevice? { devices.first { $0.id == deviceId } }

    public func ordered(_ path: String?) -> [FlutterEntry] {
        guard let path else { return entries }
        let mine = entries.filter { path.hasSuffix("/" + $0.file) }
        return mine + entries.filter { !path.hasSuffix("/" + $0.file) }
    }

    private func call(_ channel: String, _ args: [JSONValue], limit: Duration) async -> Result<JSONValue, ChannelError>? {
        let hub = hub
        return await raceTimeout(limit, fallback: nil) { await hub.call(channel, args) }
    }

    public func load(_ path: String) async {
        if listener == nil {
            listener = hub.listen { [weak self] event in self?.handle(event) }
        }
        scanToken += 1
        let mine = scanToken
        if projectRoot == nil { phase = .loading }
        async let scanReply = call("ccm:fwp-scan", [.string(path), .bool(true)], limit: scanDeadline)
        async let deviceReply = call("ccm:run-devices", [], limit: scanDeadline)
        async let snapReply = call("ccm:fwp-get", [], limit: scanDeadline)
        let (scan, list, snap) = await (scanReply, deviceReply, snapReply)
        guard mine == scanToken else { return }
        guard let scan else { return phase = .failed("timeout") }
        guard let value = try? scan.get() else { return phase = .failed("other") }
        let found = value["root"]?.string
        if projectRoot != found {
            if isLive, started { await stop() }
            state = "idle"
            current = nil
            progress = nil
            errorCode = nil
            log = []
        }
        projectRoot = found
        entries = FlutterEntry.parse(value["entries"])
        devices = list.flatMap { try? $0.get() }.map(FlutterDevice.parse) ?? []
        if device == nil { deviceId = devices.first?.id }
        if let now = snap.flatMap({ try? $0.get() }) { apply(now) }
        phase = value["flutter"]?.bool == true ? .ready : .notFlutter
    }

    public func start() async {
        askStart = false
        guard canStart, let id = deviceId, let root = projectRoot else { return }
        token += 1
        let mine = token
        started = true
        state = "starting"
        errorCode = nil
        log = []
        let reply = await call("ccm:fwp-start", [.string(root), .string(id), .null], limit: startDeadline)
        if mine != token {
            if !started { _ = await hub.call("ccm:fwp-stop") }
            return
        }
        let value = reply.flatMap { try? $0.get() }
        if value?["ok"]?.bool != true {
            started = false
            state = "failed"
            errorCode = value?["error"]?["code"]?.string ?? (reply == nil ? "timeout" : "other")
            if reply == nil { _ = await hub.call("ccm:fwp-stop") }
        }
    }

    public func show(_ id: String) async {
        let value = try? await hub.call("ccm:fwp-show", [.string(id)]).get()
        if value?["ok"]?.bool != true { errorCode = value?["error"]?["code"]?.string ?? "other" }
    }

    public func stop() async {
        token += 1
        started = false
        state = "stopped"
        progress = nil
        _ = await hub.call("ccm:fwp-stop")
    }

    public func close() {
        token += 1
        scanToken += 1
        if let listener { hub.unlisten(listener) }
        listener = nil
        askStart = false
        guard started else { return }
        started = false
        state = "stopped"
        let hub = hub
        Task { _ = await hub.call("ccm:fwp-stop") }
    }

    private func apply(_ v: JSONValue) {
        guard let projectRoot, v["root"]?.string == projectRoot else { return }
        state = v["state"]?.string ?? state
        current = v["current"]?.string
        progress = v["progress"]?.string
        errorCode = v["error"]?["code"]?.string
        log = (v["log"]?.array ?? []).suffix(40).compactMap(\.string)
        let found = FlutterEntry.parse(v["entries"])
        if !found.isEmpty { entries = found }
    }

    public func handle(_ event: ChannelEvent) {
        guard event.name == ChannelEventBridge.flutterEvent else { return }
        apply(event.payload)
    }
}
