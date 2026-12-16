import AppKit
import OrreryBridge

@MainActor
final class MenuController {
    let target: MenuTarget
    private let specJson: () -> String
    private(set) var rebuilds = 0
    private var observer: (any NSObjectProtocol)?

    init(target: MenuTarget, specJson: @escaping () -> String) {
        self.target = target
        self.specJson = specJson
        observer = NotificationCenter.default.addObserver(forName: ShortcutsBridge.changed, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.install() }
        }
    }

    func makeMenu() -> NSMenu {
        MainMenu.build(spec: MenuSpec.decode(specJson()) ?? MenuSpec(menus: []), target: target)
    }

    func install() {
        NSApplication.shared.mainMenu = makeMenu()
        rebuilds += 1
    }
}
