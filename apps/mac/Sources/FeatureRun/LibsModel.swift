import Foundation
import Observation
import OrreryBridge

public struct LibRowInfo: Equatable, Sendable, Identifiable {
    public var id: Int
    public var name: String
    public var section: String
    public var current: String
    public var latest: String?
    public var status: String
    public var bump: String
    public var vulns: Int
    public var worst: String
    public var page: String?

    public var detail: String {
        if status == "outdated", let latest { return "\(current) - \(latest)" }
        return current
    }

    public var look: RunInfo.Look {
        vulns > 0 || status == "error" ? .fail : status == "outdated" ? .warn : status == "current" ? .ok : .unknown
    }

    public var label: String {
        if vulns > 0 { return RunText.t("run.libs.vulns", ["n": "\(vulns)", "worst": worst]) }
        return switch status {
        case "outdated": RunText.t(bump == "major" ? "run.libs.major" : bump == "minor" ? "run.libs.minor" : bump == "patch" ? "run.libs.patch" : "run.libs.current")
        case "current": RunText.t("run.libs.current")
        case "error": RunText.t("run.libs.lookupFailed")
        default: RunText.t("run.libs.unknown")
        }
    }
}

@MainActor
@Observable
public final class LibsModel {
    public let root: String
    public var path: String
    public private(set) var rows: [LibRowInfo] = []
    public private(set) var prompt: String?
    public private(set) var working = false
    public private(set) var checked = false
    public private(set) var error: String?
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var generation = 0

    public init(hub: ChannelHub, root: String, kind: String) {
        self.hub = hub
        self.root = root
        path = Self.defaultPath(root, kind)
    }

    static func defaultPath(_ root: String, _ kind: String) -> String {
        RunText.join(root, kind == "android" ? "gradle/libs.versions.toml" : kind == "npm" ? "package.json" : "pubspec.yaml")
    }

    public var canCheck: Bool { !working && !path.trimmingCharacters(in: .whitespaces).isEmpty }
    public var outdated: Int { rows.filter { $0.status == "outdated" }.count }
    public var vulnerable: Int { rows.filter { $0.vulns > 0 }.count }

    static func parse(_ report: JSONValue) -> [LibRowInfo] {
        report.objects("rows").enumerated().map { i, r in
            LibRowInfo(
                id: i, name: r.text("name"), section: r.text("section"), current: r.text("current"), latest: r.opt("latest"),
                status: r.text("status"), bump: r.text("bump"), vulns: Int(r.num("vulns")), worst: r.text("worst"), page: r.opt("page")
            )
        }
    }

    public func check() async {
        guard canCheck else { return }
        generation += 1
        let mine = generation
        let file = path.trimmingCharacters(in: .whitespaces)
        let name = (file as NSString).lastPathComponent
        guard RunToolsCore.scanDeps(fileName: name, text: "") != nil else {
            error = RunText.t("run.libs.unsupported")
            return
        }
        working = true
        error = nil
        rows = []
        prompt = nil
        checked = false
        await run(file, name, mine)
        if mine == generation { working = false }
    }

    private func fail(_ code: String) {
        error = RunText.t("run.libs.failed", ["error": code])
    }

    private func run(_ file: String, _ name: String, _ mine: Int) async {
        let read = await hub.call("ccm:read-file", [.string(file)])
        guard mine == generation else { return }
        let text: String
        switch read {
        case .success(let v) where v.text("kind") == "text": text = v.text("text")
        case .success(let v):
            fail(v.opt("kind") ?? "unavailable")
            return
        case .failure(let e):
            error = e.shown
            return
        }
        let scan = await Task.detached { RunToolsCore.scanDeps(fileName: name, text: text) }.value
        guard mine == generation, let scan else { return }
        show(file, scan, lookups: .array([]), vulns: .array([]))
        checked = true
        guard !(scan.deps.array ?? []).isEmpty else { return }
        let found = await hub.call("ccm:libs-check", [.object(["queries": scan.queries])])
        guard mine == generation else { return }
        let lookups: JSONValue
        switch found {
        case .success(let v) where v.flag("ok"): lookups = v["results"] ?? .array([])
        case .success(let v):
            fail(v.opt("error") ?? "failed")
            return
        case .failure(let e):
            error = e.shown
            return
        }
        show(file, scan, lookups: lookups, vulns: .array([]))
        let risky = await hub.call("ccm:libs-vulns", [.object(["queries": scan.vulnQueries])])
        guard mine == generation else { return }
        if case .success(let v) = risky, v.flag("ok") {
            show(file, scan, lookups: lookups, vulns: v["results"] ?? .array([]))
        }
    }

    private func show(_ file: String, _ scan: LibsScan, lookups: JSONValue, vulns: JSONValue) {
        let report = RunToolsCore.libsReportValue(path: file, deps: scan.deps, lookups: lookups, vulns: vulns)
        rows = Self.parse(report)
        prompt = report.opt("prompt")
    }
}
