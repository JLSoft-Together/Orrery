import Foundation
import OrreryBridge

extension DiskModel {
    public var sunItems: [SunItem] {
        children.value.map { Sunburst.build($0.items, kids: sunKids) } ?? []
    }

    public var sunExpanded: Int { sunKids.count }

    public func loadSunKids() async {
        guard mode == .sun, let root = path, let listed = children.value?.items else { return }
        let dirs = listed.filter(\.dir).prefix(Sunburst.kidsTop).map(\.path).filter { sunKids[$0] == nil && !sunLoading.contains($0) }
        guard !dirs.isEmpty else { return }
        sunLoading.formUnion(dirs)
        let epoch = sunEpoch
        let hub = hub
        let calls = dirs.map { dir in
            (dir, Task { @MainActor in await hub.call("ccm:diskmap-children", DiskDTO.childrenArgs(path: dir, limit: Sunburst.kidsLimit)) })
        }
        for (dir, call) in calls {
            let reply = await call.value
            guard sunEpoch == epoch, path == root else { continue }
            sunLoading.remove(dir)
            if case .success(let v) = reply, let items = DiskDTO.children(v)?.items { sunKids[dir] = items }
        }
    }

    public func sunPick(_ entry: DiskEntry, additive: Bool) async {
        if additive || !entry.dir {
            toggle(entry.path)
        } else {
            await open(entry.path)
        }
    }

    func dropSunKids() {
        sunEpoch += 1
        sunKids = [:]
        sunLoading = []
    }
}
