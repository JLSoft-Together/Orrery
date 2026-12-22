import Foundation
import Observation
import OrreryBridge

public enum DiskTab: String, Sendable, CaseIterable {
    case files, clean, dupes, apps, snapshots, move, memory, organize, agent
}

@MainActor
@Observable
public final class DiskTools {
    public var tab: DiskTab = .files
    public let clean: CleanModel
    public let dupes: DupesModel
    public let apps: AppsModel
    public let snap: SnapModel
    public let move: MoveModel
    public let memory: MemoryModel
    public let organize: OrganizeModel
    public let agent: AgentDataModel
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var listener: UUID?

    public init(hub: ChannelHub) {
        self.hub = hub
        clean = CleanModel(hub: hub)
        dupes = DupesModel(hub: hub)
        apps = AppsModel(hub: hub)
        snap = SnapModel(hub: hub)
        move = MoveModel(hub: hub)
        memory = MemoryModel(hub: hub)
        organize = OrganizeModel(hub: hub)
        agent = AgentDataModel(hub: hub)
    }

    public func start() {
        guard listener == nil else { return }
        listener = hub.listen { [weak self] ev in
            self?.clean.handle(ev)
            self?.dupes.handle(ev)
            self?.snap.handle(ev)
            self?.move.handle(ev)
            self?.organize.handle(ev)
            self?.agent.handle(ev)
        }
    }
}
