import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum RenderPhase: Sendable, Equatable {
    case checking, outside, tooLarge, unavailable, notInstalled, confirming
    case downloading(Int)
    case installFailed(String)
    case javaMissing(String)
    case rendering, ready, denied
    case failed(code: String, detail: String)
}

@MainActor
@Observable
public final class RenderPreviewModel {
    public typealias Fetch = @Sendable (URL) async -> Data?

    public private(set) var phase = RenderPhase.checking
    public private(set) var result: RenderResult?
    public private(set) var image: PreviewImage?
    public private(set) var renderer = RendererInfo()
    public private(set) var options = RenderOptions()
    public private(set) var stalled = false
    public private(set) var removing = false
    public private(set) var removeNote: String?
    public private(set) var askingAccess = false
    public var askRemove = false

    public let root: String
    public let kind: RenderKind
    public let path: String

    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private let fetch: Fetch
    @ObservationIgnored private var text = ""
    @ObservationIgnored private var token = 0
    @ObservationIgnored private var listener: UUID?
    @ObservationIgnored private var stallTask: Task<Void, Never>?
    @ObservationIgnored var statusDeadline: Duration = .seconds(20)
    @ObservationIgnored var renderDeadline: Duration = .seconds(90)
    @ObservationIgnored var stallDeadline: Duration = .seconds(120)

    public init(root: String, path: String, kind: RenderKind, hub: ChannelHub, fetch: @escaping Fetch = { await PreviewImage.fetch($0) }) {
        self.root = root
        self.path = path
        self.kind = kind
        self.hub = hub
        self.fetch = fetch
    }

    public func show(_ source: String) async {
        listen()
        if source == text, phase == .ready || phase == .rendering { return }
        text = source
        token += 1
        guard RenderRules.inside(path, root: root) else { return drop(.outside) }
        guard source.utf8.count <= RenderRules.maxSourceBytes else { return drop(.tooLarge) }
        if renderer.bundle == "ready", renderer.available, renderer.javaProblem == nil {
            await render()
        } else {
            await check()
        }
    }

    public func close() {
        token += 1
        stallTask?.cancel()
        if let listener { hub.unlisten(listener) }
        listener = nil
        if phase == .rendering { phase = .checking }
    }

    public func retry() async {
        token += 1
        phase = .checking
        await check()
    }

    public func set(_ next: RenderOptions) async {
        guard next != options else { return }
        options = next
        guard phase == .ready || phase == .rendering || isRenderFailure else { return }
        token += 1
        await render()
    }

    private var isRenderFailure: Bool {
        if case .failed = phase { return true }
        return false
    }

    private func drop(_ next: RenderPhase) {
        result = nil
        image = nil
        phase = next
    }

    private func listen() {
        guard listener == nil else { return }
        listener = hub.listen { [weak self] event in self?.handle(event) }
    }

    private func call(_ channel: String, _ args: [JSONValue] = [], limit: Duration) async -> Result<JSONValue, ChannelError>? {
        let hub = hub
        return await raceTimeout(limit, fallback: nil) { await hub.call(channel, args) }
    }

    private func check() async {
        let mine = token
        async let installReply = call("ccm:layout-install-status", limit: statusDeadline)
        async let statusReply = call("ccm:layout-status", limit: statusDeadline)
        let (install, status) = await (installReply, statusReply)
        guard mine == token else { return }
        guard let install, let status else { return drop(.failed(code: "timeout", detail: "")) }
        switch (install, status) {
        case (.success(let i), .success(let s)): renderer = RendererInfo.parse(install: i, status: s)
        case (.failure(let e), _), (_, .failure(let e)): return drop(.failed(code: "other", detail: e.detail))
        }
        if !renderer.available { return drop(.unavailable) }
        switch renderer.bundle {
        case "downloading": progress(renderer.percent)
        case "error": drop(.installFailed(renderer.code ?? ""))
        case "ready":
            if let java = renderer.javaProblem { return drop(.javaMissing(java)) }
            await render()
        default: drop(.notInstalled)
        }
    }

    private func render() async {
        token += 1
        let mine = token
        phase = .rendering
        removeNote = nil
        let channel = kind == .layout ? "ccm:layout-render" : "ccm:drawable-render"
        let reply = await call(channel, RenderRules.args(kind, file: path, text: text, options: options), limit: renderDeadline)
        guard mine == token else { return }
        guard let reply else { return drop(.failed(code: "timeout", detail: "")) }
        let value: JSONValue
        switch reply {
        case .success(let v): value = v
        case .failure(let e): return drop(.failed(code: "other", detail: e.detail))
        }
        guard value["ok"]?.bool == true else { return await refused(value) }
        let parsed = RenderResult.parse(value)
        var shot: PreviewImage?
        if let raw = parsed.url {
            if let url = URL(string: raw), let data = await fetch(url) {
                shot = await Task.detached(priority: .userInitiated) { PreviewImage.decode(data) }.value
            }
            guard mine == token else { return }
            guard shot != nil else { return drop(.failed(code: "image", detail: "")) }
        }
        result = parsed
        image = shot
        phase = .ready
    }

    private func refused(_ value: JSONValue) async {
        let code = value["code"]?.string ?? "other"
        switch code {
        case "denied": drop(.denied)
        case "too-large": drop(.tooLarge)
        case "jdk-missing", "jdk-old": drop(.javaMissing(code))
        case "bundle-missing":
            renderer.bundle = "missing"
            renderer.installed = false
            drop(.notInstalled)
        case "jar-missing":
            renderer.available = false
            drop(.unavailable)
        default: drop(.failed(code: code, detail: value["detail"]?.string ?? ""))
        }
    }

    public func download() async {
        guard phase == .notInstalled || isInstallFailure else { return }
        phase = .confirming
        let hub = hub
        let reply = await hub.call("ccm:layout-download")
        guard phase == .confirming || isDownloading else { return }
        stallTask?.cancel()
        stalled = false
        switch reply {
        case .success(let v):
            switch v["state"]?.string {
            case "downloading": progress(v["pct"]?.int ?? 0)
            case "error": drop(.installFailed(v["code"]?.string ?? ""))
            default:
                phase = .checking
                await check()
            }
        case .failure(let e): drop(.installFailed(e.detail))
        }
    }

    private var isDownloading: Bool {
        if case .downloading = phase { return true }
        return false
    }

    private var isInstallFailure: Bool {
        if case .installFailed = phase { return true }
        return false
    }

    private func progress(_ percent: Int) {
        phase = .downloading(min(max(percent, 0), 100))
        stalled = false
        stallTask?.cancel()
        stallTask = KitTimer.delayed(stallDeadline) { [weak self] in self?.stalled = true }
    }

    public func handle(_ event: ChannelEvent) {
        guard event.name == ChannelEventBridge.layoutEvent, event.payload["type"]?.string == "bundle", let status = event.payload["status"] else { return }
        switch status["state"]?.string {
        case "downloading":
            if phase == .notInstalled || phase == .confirming || phase == .checking || isDownloading || isInstallFailure {
                progress(status["pct"]?.int ?? 0)
            }
        case "ready":
            if isDownloading {
                stallTask?.cancel()
                phase = .checking
                Task { await self.check() }
            }
        case "error":
            if isDownloading {
                stallTask?.cancel()
                drop(.installFailed(status["code"]?.string ?? ""))
            }
        case "missing":
            renderer.bundle = "missing"
            if phase == .ready {
                token += 1
                drop(.checking)
                Task { await self.check() }
            }
        default: break
        }
    }

    public func remove() async {
        askRemove = false
        guard !removing else { return }
        removing = true
        removeNote = nil
        token += 1
        let reply = await hub.call("ccm:layout-uninstall")
        removing = false
        let value = try? reply.get()
        if value?["ok"]?.bool == true {
            renderer = RendererInfo()
            drop(.checking)
            await check()
        } else {
            removeNote = value?["code"]?.string == "busy" ? "m15.remove.busy" : "m15.remove.failed"
            if phase == .rendering { await render() }
        }
    }

    public func allowAccess() async {
        guard phase == .denied, !askingAccess else { return }
        askingAccess = true
        let reply = await hub.call("ccm:request-access", [.string(path)])
        askingAccess = false
        guard (try? reply.get())?.bool == true, phase == .denied else { return }
        token += 1
        await render()
    }
}
