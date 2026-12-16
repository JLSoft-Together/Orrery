import AppKit

@MainActor
final class MenuController {
    let target: MenuTarget
    private let specJson: () -> String
    private(set) var rebuilds = 0

    init(target: MenuTarget, specJson: @escaping () -> String) {
        self.target = target
        self.specJson = specJson
    }

    func makeMenu() -> NSMenu {
        MainMenu.build(spec: MenuSpec.decode(specJson()) ?? MenuSpec(menus: []), target: target)
    }

    func install() {
        NSApplication.shared.mainMenu = makeMenu()
        rebuilds += 1
    }
}
