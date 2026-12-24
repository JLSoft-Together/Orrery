import Foundation
import OrreryBridge

enum PaneAgent {
    static let maxDepth = 12

    static func inside(shell: Int, agents: [Int], parent: (Int) -> Int?) -> Bool {
        guard shell > 1 else { return false }
        return agents.contains { agent in
            var pid = agent
            for _ in 0..<maxDepth {
                if pid == shell { return true }
                guard let up = parent(pid), up > 1, up != pid else { return false }
                pid = up
            }
            return false
        }
    }
}

extension AppModel {
    func hasAgent(under shell: Int) -> Bool {
        let agents = monitor.state.terminals.values.filter { !$0.isEnded && ($0.provider == .claude || $0.provider == .codex) }.compactMap(\.processId)
        return PaneAgent.inside(shell: shell, agents: agents, parent: Self.parentPid)
    }
}
