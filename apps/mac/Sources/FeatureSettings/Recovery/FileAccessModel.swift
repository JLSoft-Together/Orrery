import Foundation
import Observation
import OrreryBridge

public enum FileAccessNote: Sendable, Equatable {
    case granted(String)
    case forgotten
    case failed
}

@MainActor
@Observable
public final class FileAccessModel {
    public static let channel = "ccm:full-access"

    @ObservationIgnored public var hub: ChannelHub?
    @ObservationIgnored private let store: SettingsChannelStore
    public private(set) var busy = false
    public private(set) var asking = false
    public private(set) var note: FileAccessNote?
    @ObservationIgnored private var epoch = 0

    public init(store: SettingsChannelStore) {
        self.store = store
    }

    private func run(_ channel: String, _ args: [JSONValue]) async -> (JSONValue?, live: Bool)? {
        guard !busy else { return nil }
        let mine = epoch
        busy = true
        note = nil
        let reply = await hub?.call(channel, args) ?? .failure(.offline)
        busy = false
        if case .success(let v) = reply { return (v, mine == epoch) }
        return (nil, mine == epoch)
    }

    public func setFull(_ on: Bool) async {
        guard let done = await run(Self.channel, [.bool(on)]) else { return }
        if let v = done.0, v.bool != nil {
            store.put(Self.channel, v)
        } else if done.live {
            note = .failed
        }
    }

    public func grant() async {
        guard let done = await run("ccm:grant-folder", []), done.live else { return }
        switch done.0 {
        case .some(.string(let path)): note = .granted(path)
        case .some(.null): break
        default: note = .failed
        }
    }

    public func askForget() {
        guard !busy else { return }
        asking = true
    }

    public func dropAsk() {
        asking = false
    }

    public func forget() async {
        guard asking else { return }
        asking = false
        guard let done = await run("ccm:forget-grants", []), done.live else { return }
        note = done.0?.bool == true ? .forgotten : .failed
    }

    public func leave() {
        epoch += 1
        asking = false
        note = nil
    }
}
