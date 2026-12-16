import OrreryBridge
import OrreryUI

struct SharedZoomStore: ZoomStore {
    let core: CoreZoomStore

    func load() -> Double { core.load() }

    func save(_ level: Double) { core.save(level) }
}
