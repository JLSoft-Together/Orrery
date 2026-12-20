import Foundation
import OrreryBridge

public enum CloseStep: Equatable, Sendable {
    case nothing
    case remove([String])
    case ask(ids: [String], busy: [String])
}

public enum CloseFlow {
    public static let listMax = 5

    public static func isBusy(_ status: SessionStatus?) -> Bool { status == .working }

    public static func plan(ids: [String], tabs: [PaneTab], status: (PaneTab) -> SessionStatus?) -> CloseStep {
        let live = ids.filter { id in tabs.contains { $0.id == id } }
        guard !live.isEmpty else { return .nothing }
        let busy = live.filter { id in tabs.first { $0.id == id }.map { isBusy(status($0)) } ?? false }
        return busy.isEmpty ? .remove(live) : .ask(ids: live, busy: busy)
    }

    public static func listing(_ titles: [String]) -> String {
        let shown = titles.prefix(listMax).joined(separator: "\n")
        let rest = titles.count - listMax
        return rest > 0 ? "\(shown)\n+\(rest)" : shown
    }
}
