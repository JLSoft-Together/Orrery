import Foundation
import Observation
import OrreryBridge

public struct ToolSettings: Equatable, Sendable {
    public var flutterSdk: String?
    public var androidSdk: String?
    public var jdk: String?
    public var overrides: [(String, String)] = []

    public static func == (a: ToolSettings, b: ToolSettings) -> Bool {
        a.flutterSdk == b.flutterSdk && a.androidSdk == b.androidSdk && a.jdk == b.jdk && a.overrides.elementsEqual(b.overrides, by: ==)
    }

    init() {}

    init(_ v: JSONValue) {
        flutterSdk = v.opt("flutterSdk")
        androidSdk = v.opt("androidSdk")
        jdk = v.opt("jdk")
        overrides = (v["flutterSdkProjects"]?.object ?? [:]).compactMap { k, s in s.string.map { (k, $0) } }.sorted { $0.0 < $1.0 }
    }
}

@MainActor
@Observable
public final class ToolchainModel {
    public let root: String
    public private(set) var kind: String
    public private(set) var settings = ToolSettings()
    public private(set) var checks: Load<[RunInfo]> = .idle
    public private(set) var error: String?
    public private(set) var busy = false
    public var path = ""
    public var confirmSet: String?
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var generation = 0

    public init(hub: ChannelHub, root: String, kind: String) {
        self.hub = hub
        self.root = root
        self.kind = kind == "android" ? "android" : "flutter"
    }

    public var canSet: Bool { !busy && path.trimmingCharacters(in: .whitespaces).hasPrefix("/") }
    public var canClear: Bool { !busy && !settings.overrides.isEmpty }
    public var badCount: Int { (checks.value ?? []).filter { $0.look == .fail }.count }

    public func pick(_ next: String) async {
        guard next != kind else { return }
        kind = next
        await load()
    }

    public func load() async {
        generation += 1
        let mine = generation
        checks = .loading
        error = nil
        let s = await hub.call("ccm:run-settings", [])
        guard mine == generation else { return }
        switch s {
        case .success(let v): settings = ToolSettings(v)
        case .failure(let e):
            checks = .failed(e)
            return
        }
        let r = await hub.call("ccm:run-toolchain", [.string(root), .string(kind)])
        guard mine == generation else { return }
        switch r {
        case .success(let v):
            if let e = v["error"], e.object != nil { error = RunText.t("run.tc.failed", ["error": e.opt("code") ?? "failed"]) }
            checks = .ready(Self.rows(v))
        case .failure(let e):
            checks = .failed(e)
        }
    }

    static func rows(_ v: JSONValue) -> [RunInfo] {
        v.objects("checks").enumerated().map { i, c in
            let status = c.opt("status") ?? "warning"
            let messages = c.objects("messages").map { $0.text("text") }.joined(separator: " | ")
            let summary = c.text("summary")
            let look: RunInfo.Look = status == "ok" ? .ok : status == "error" ? .fail : .warn
            let label = status == "ok" ? "run.tc.ok" : status == "error" ? "run.tc.error" : "run.tc.warning"
            return RunInfo(id: "chk:\(i)", title: c.text("name"), detail: messages.isEmpty ? summary : messages, meta: messages.isEmpty ? "" : summary, look: look, status: RunText.t(label))
        }
    }

    public func requestSet() {
        let p = path.trimmingCharacters(in: .whitespaces)
        guard p.hasPrefix("/") else {
            error = RunText.t("run.tc.needAbs")
            return
        }
        confirmSet = p
    }

    public func confirm() async {
        guard let p = confirmSet else { return }
        confirmSet = nil
        await apply(.string(p))
    }

    public func clear() async {
        guard canClear else { return }
        await apply(.null)
    }

    private func apply(_ value: JSONValue) async {
        guard !busy else { return }
        busy = true
        let r = await hub.call("ccm:run-project-sdk-set", [.string(root), value])
        busy = false
        switch r {
        case .success(.null): error = RunText.t("run.tc.refused")
        case .success:
            path = ""
            await load()
        case .failure(let e): error = e.shown
        }
    }
}
