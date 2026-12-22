import Foundation
import Observation
import OrreryBridge

@MainActor
@Observable
public final class RestoreModel {
    public enum Phase: Sendable, Equatable {
        case idle, picking, preview, applying
    }

    @ObservationIgnored public var hub: ChannelHub?
    @ObservationIgnored public var applyLocal: (([String: String]) -> Int)?
    public private(set) var phase = Phase.idle
    public private(set) var preview: RestorePreview?
    public private(set) var selected: Set<String> = []
    public private(set) var failure: String?
    public private(set) var done: RestoreDone?
    @ObservationIgnored private var epoch = 0

    public init() {}

    private func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        guard let hub else { return .failure(.offline) }
        return await hub.call(channel, args)
    }

    private func close() {
        preview = nil
        selected = []
        phase = .idle
    }

    public func pick() async {
        guard phase == .idle else { return }
        let mine = epoch
        phase = .picking
        failure = nil
        let reply = await call("ccm:backup-pick", [])
        guard mine == epoch else { return }
        phase = .idle
        guard case .success(let v) = reply else {
            failure = "m11.restore.err.failed"
            return
        }
        if v["ok"]?.bool == false {
            failure = RestoreFailure.key(v["error"]?.string ?? "")
            return
        }
        guard let next = RestorePreview(v) else {
            failure = "m11.restore.err.invalid"
            return
        }
        preview = next
        selected = Set(next.selectable)
        phase = .preview
    }

    public func toggle(_ id: String) {
        guard phase == .preview, preview?.selectable.contains(id) == true else { return }
        if selected.remove(id) == nil { selected.insert(id) }
    }

    public func cancel() {
        guard phase == .preview else { return }
        failure = nil
        close()
    }

    public func apply() async {
        guard phase == .preview, let preview, !selected.isEmpty else { return }
        let picked = preview.selectable.filter { selected.contains($0) }
        phase = .applying
        failure = nil
        let reply = await call("ccm:backup-apply", [.string(preview.token), .array(picked.map { .string($0) }), .string(preview.file)])
        guard case .success(let v) = reply else {
            failure = "m11.restore.err.unknownState"
            close()
            return
        }
        if v["ok"]?.bool == true {
            let local = v["stored"]?.bool == true ? nil : v["local"]?.object?.compactMapValues(\.string)
            done = RestoreDone(sections: picked, settings: local.flatMap { applyLocal?($0) } ?? 0)
            close()
            return
        }
        let code = v["error"]?.string ?? ""
        failure = RestoreFailure.key(code)
        if code == "cancelled" || code == "write" {
            phase = .preview
        } else {
            close()
        }
    }

    public func leave() {
        guard phase != .applying else { return }
        epoch += 1
        failure = nil
        close()
    }
}
