import Foundation
import Observation
import OrreryBridge

@MainActor
@Observable
public final class UpdateModel {
    public static let eventName = "ccm:update-event"
    public static let pollSeconds = 1.0
    nonisolated(unsafe) public static var pollSecondsOverride: Double?

    public private(set) var load: Load<UpdateSnapshot> = .idle
    public private(set) var checking = false
    public private(set) var callError: ChannelError?
    public var confirmQuit = false
    @ObservationIgnored public var hub: ChannelHub? {
        didSet { if hub == nil { stopListening() } }
    }
    @ObservationIgnored private var listener: UUID?
    @ObservationIgnored private var poll: Task<Void, Never>?

    public init(hub: ChannelHub? = nil) {
        self.hub = hub
    }

    public var snapshot: UpdateSnapshot? { load.value }

    public var canRestart: Bool { snapshot?.phase == "ready" && snapshot?.pageOnly == false }

    public func refresh() async {
        startListening()
        if snapshot == nil { load = .loading }
        await call("ccm:update-state", [])
    }

    public func check() async {
        guard !checking else { return }
        checking = true
        await call("ccm:update-check", [])
        checking = false
    }

    public func download() async { await call("ccm:update-download", []) }
    public func cancel() async { await call("ccm:update-cancel", []) }
    public func skip() async {
        guard let v = snapshot?.version else { return }
        await call("ccm:update-skip", [.string(v)])
    }
    public func setAutoCheck(_ on: Bool) async { await call("ccm:update-auto", [.bool(on)]) }
    public func openPage() async { _ = await hub?.call("ccm:update-page", []) }
    public func reveal() async { _ = await hub?.call("ccm:update-reveal", []) }

    public func requestInstall() {
        guard canRestart else { return }
        confirmQuit = true
    }

    public func cancelInstall() {
        confirmQuit = false
    }

    public func confirmInstall() async {
        confirmQuit = false
        guard canRestart else { return }
        await call("ccm:update-install", [])
    }

    public func apply(_ v: JSONValue) {
        guard v["phase"]?.string != nil else { return }
        load = .ready(UpdateSnapshot(v))
        callError = nil
        schedulePoll()
    }

    public func stopListening() {
        if let listener, let hub { hub.unlisten(listener) }
        listener = nil
        poll?.cancel()
        poll = nil
    }

    private func call(_ channel: String, _ args: [JSONValue]) async {
        guard let hub else {
            if snapshot == nil { load = .failed(.offline) }
            callError = .offline
            return
        }
        switch await hub.call(channel, args) {
        case .success(let v): apply(v)
        case .failure(let e):
            callError = e
            if snapshot == nil { load = .failed(e) }
        }
    }

    private func startListening() {
        guard listener == nil, let hub else { return }
        listener = hub.listen { [weak self] ev in
            guard ev.name == Self.eventName else { return }
            self?.apply(ev.payload)
        }
    }

    private func schedulePoll() {
        guard poll == nil, snapshot?.downloading == true else { return }
        poll = Task { [weak self] in
            while !Task.isCancelled {
                try? await Task.sleep(for: .seconds(Self.pollSecondsOverride ?? Self.pollSeconds))
                guard let self, !Task.isCancelled else { return }
                guard self.snapshot?.downloading == true else {
                    self.poll = nil
                    return
                }
                if let hub = self.hub, case .success(let v) = await hub.call("ccm:update-state", []) {
                    self.applyPolled(v)
                }
            }
        }
    }

    private func applyPolled(_ v: JSONValue) {
        guard v["phase"]?.string != nil else { return }
        load = .ready(UpdateSnapshot(v))
    }
}
