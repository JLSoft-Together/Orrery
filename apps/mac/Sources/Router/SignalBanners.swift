import SwiftUI
import OrreryBridge
import OrreryUI
import FeatureOrbit

struct SignalBanners: View {
    let app: AppModel

    var body: some View {
        let conflicts = app.portConflicts
        if app.awaySummary != nil || !conflicts.isEmpty {
            VStack(spacing: Space.sm) {
                if let s = app.awaySummary {
                    AwayBanner(summary: s, open: { app.openSession($0) }, dismiss: { app.awaySummary = nil })
                }
                if let c = conflicts.first {
                    PortConflictBanner(
                        conflict: c, more: conflicts.count - 1,
                        sessionTitle: app.monitor.state.terminals[c.sessionId]?.displayName,
                        holderTitle: c.holder?.sessionId.flatMap { app.monitor.state.terminals[$0]?.displayName },
                        view: { app.viewConflict(c) }, ignore: { app.ignoreConflict(c) }
                    )
                }
            }
        }
    }
}

extension AppModel {
    public var focusMode: Bool { page == .workspace && workspaceFocusMode }

    public var compactActions: OrbitActions {
        var a = orbitActions
        a.open = { [weak self] in self?.openFromCompact($0) }
        return a
    }
}
