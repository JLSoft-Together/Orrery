import Foundation
import OrreryBridge

@MainActor
final class FolderWatch {
    private let hub: ChannelHub
    private var wanted: String?
    private var held: String?
    private var running = false

    init(hub: ChannelHub) {
        self.hub = hub
    }

    func want(_ dir: String?) {
        guard wanted != dir else { return }
        wanted = dir
        guard !running else { return }
        running = true
        Task { await settle() }
    }

    private func settle() async {
        while held != wanted {
            if let old = held {
                held = nil
                _ = await hub.call("ccm:unwatch", [.string(old)])
                continue
            }
            guard let dir = wanted else { continue }
            if case .success(.bool(true)) = await hub.call("ccm:watch", [.string(dir)]) {
                held = dir
            } else if wanted == dir {
                wanted = nil
            }
        }
        running = false
    }
}
