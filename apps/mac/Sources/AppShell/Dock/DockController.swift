import AppKit

@MainActor
final class DockController {
    private var model = DockModel()
    private let setLabel: (String?) -> Void
    private let isActive: () -> Bool
    private let attract: () -> Void

    init(
        setLabel: @escaping (String?) -> Void = { NSApp.dockTile.badgeLabel = $0 },
        isActive: @escaping () -> Bool = { NSApp.isActive },
        attract: @escaping () -> Void = { _ = NSApp.requestUserAttention(.informationalRequest) }
    ) {
        self.setLabel = setLabel
        self.isActive = isActive
        self.attract = attract
    }

    func update(waiting: Int) {
        let out = model.update(waiting: waiting, active: isActive())
        setLabel(out.label)
        if out.bounce { attract() }
    }

    func setBadge(count: Int) {
        setLabel(DockModel.label(count))
    }
}
