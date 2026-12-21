import AppKit

@MainActor
final class DockController {
    private let setLabel: (String?) -> Void

    init(setLabel: @escaping (String?) -> Void = { NSApp.dockTile.badgeLabel = $0 }) {
        self.setLabel = setLabel
    }

    func setBadge(count: Int) {
        setLabel(DockModel.label(count))
    }
}
