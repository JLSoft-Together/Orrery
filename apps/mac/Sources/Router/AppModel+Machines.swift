import Foundation
import OrreryBridge
import OrreryUI
import FeatureWorkspace
import FeatureLaunch

public struct MachineState {
    public var info: MachineInfo
    public var state: MonitorState
}

extension AppModel {
    var localInfo: MachineInfo {
        MachineInfo(id: MachineInfo.localId, name: machineName, link: .local, reach: monitor.isStale ? .stale : .online)
    }

    public var machineStates: [MachineState] {
        [MachineState(info: localInfo, state: monitor.state)] + hub.peers.map { MachineState(info: $0.info, state: $0.state) }
    }

    func machine(_ id: String) -> MachineInfo? {
        id == MachineInfo.localId ? localInfo : hub.peer(id)?.info
    }

    func state(of machine: String) -> MonitorState? {
        machine == MachineInfo.localId ? monitor.state : hub.peer(machine)?.state
    }

    public func session(_ ref: SessionRef) -> TerminalSession? {
        state(of: ref.machine)?.terminals[ref.id]
    }

    public func header(for tab: PaneTab) -> PaneHeaderInfo {
        guard let ref = tab.session, let t = session(ref) else {
            var info = PaneHeaderInfo(machine: machineName, project: Format.lastPathComponent(tab.cwd), branch: nil, status: nil)
            if tab.session == nil, tab.source == .shell { info.limitResetsAt = toolModels.limits.byTab[tab.id] }
            return info
        }
        let name = machine(ref.machine)?.name ?? ref.machine
        let changes = ref.isLocal && t.status != .working ? t.diff?.files : nil
        var info = PaneHeaderInfo(machine: name, project: Format.lastPathComponent(t.cwd), branch: t.gitBranch, status: t.status, changes: changes)
        info.limitResetsAt = LimitReset.date(t.limitHit?.resetsAt, now: Date()) == nil ? nil : t.limitHit?.resetsAt
        if ref.isLocal {
            info.clash = ClashFinder.find(session: ref.id, state: monitor.state, ignored: clashIgnoredPaths(ref.id))
            info.mcpMissing = mcpWatch.missing.contains(tab.id)
            info.external = isExternal(ref)
        }
        return info
    }

    public func status(for tab: PaneTab) -> SessionStatus? {
        tab.session.flatMap { session($0)?.status }
    }

    func launchMachines() -> [LaunchMachine] {
        machineStates.map { m in
            var seen = Set<String>()
            let projects = m.state.orderedTerminals
                .sorted { ($0.lastActivityAt ?? "") > ($1.lastActivityAt ?? "") }
                .compactMap { t -> LaunchProject? in
                    guard let cwd = t.cwd, seen.insert(cwd).inserted else { return nil }
                    let name = Format.lastPathComponent(cwd) ?? cwd
                    return LaunchProject(path: cwd, name: t.gitBranch.map { "\(name) (\($0))" } ?? name)
                }
            return LaunchMachine(info: m.info, sessionCount: m.state.terminals.count, projects: projects)
        }
    }
}
