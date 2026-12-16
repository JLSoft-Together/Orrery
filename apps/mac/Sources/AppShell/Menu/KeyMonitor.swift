import AppKit
import OrreryUI
import Router

struct KeyContext: Equatable {
    var capturing = false
    var terminalFocused = false
    var modalOpen = false
    var toastOpen = false
}

enum KeyDecision: Equatable {
    case pass
    case dismissToast
    case overview(reverse: Bool)
    case command(CommandId)
}

enum KeyRouter {
    static func decide(_ s: Shortcut?, keyCode: UInt16, ctx: KeyContext, menuChords: Set<Shortcut>) -> KeyDecision {
        if keyCode == 53, ctx.toastOpen, !ctx.capturing, !ctx.terminalFocused, !ctx.modalOpen, s?.mods.isEmpty ?? true { return .dismissToast }
        guard let s else { return .pass }
        if ctx.capturing { return .pass }
        if keyCode == 48, s.mods.contains(.control), !s.mods.contains(.command), !s.mods.contains(.option) {
            return .overview(reverse: s.mods.contains(.shift))
        }
        if menuChords.contains(s) { return .pass }
        if ctx.terminalFocused, !s.mods.contains(.command) { return .pass }
        if ctx.modalOpen { return .pass }
        guard let cmd = CommandId.allCases.first(where: { $0.shortcut == s }) else { return .pass }
        return .command(cmd)
    }
}

@MainActor
final class KeyMonitor {
    private var token: Any?
    private let context: () -> KeyContext
    private let menuChords: () -> Set<Shortcut>
    private let controlReleased: () -> Void
    private let modifiersReleased: () -> Void
    private let overview: (Bool) -> Void
    private let command: (CommandId) -> Void
    private let dismissToast: () -> Void

    init(context: @escaping () -> KeyContext, menuChords: @escaping () -> Set<Shortcut>, controlReleased: @escaping () -> Void, modifiersReleased: @escaping () -> Void, overview: @escaping (Bool) -> Void, command: @escaping (CommandId) -> Void, dismissToast: @escaping () -> Void = {}) {
        self.dismissToast = dismissToast
        self.context = context
        self.menuChords = menuChords
        self.controlReleased = controlReleased
        self.modifiersReleased = modifiersReleased
        self.overview = overview
        self.command = command
    }

    func install() {
        guard token == nil else { return }
        token = NSEvent.addLocalMonitorForEvents(matching: [.keyDown, .flagsChanged]) { [weak self] event in
            let flags = event.modifierFlags.intersection(.deviceIndependentFlagsMask).rawValue
            let isFlags = event.type == .flagsChanged
            let code = event.keyCode
            let chars = event.charactersIgnoringModifiers
            let consumed = MainActor.assumeIsolated {
                self?.handle(flags: NSEvent.ModifierFlags(rawValue: flags), flagsChanged: isFlags, keyCode: code, characters: chars) ?? false
            }
            return consumed ? nil : event
        }
    }

    func remove() {
        if let token { NSEvent.removeMonitor(token) }
        token = nil
    }

    func handle(flags mods: NSEvent.ModifierFlags, flagsChanged: Bool, keyCode: UInt16, characters: String?) -> Bool {
        if flagsChanged {
            if !mods.contains(.control) { controlReleased() }
            if !mods.contains(.control) || !mods.contains(.option) { modifiersReleased() }
            return false
        }
        let s = KeyChord.shortcut(keyCode: keyCode, characters: characters, flags: mods)
        switch KeyRouter.decide(s, keyCode: keyCode, ctx: context(), menuChords: menuChords()) {
        case .pass: return false
        case .dismissToast:
            dismissToast()
            return true
        case .overview(let reverse):
            overview(reverse)
            return true
        case .command(let cmd):
            command(cmd)
            return true
        }
    }
}

extension KeyMonitor {
    static func menuShortcuts(_ menu: NSMenu?) -> Set<Shortcut> {
        var out = Set<Shortcut>()
        func walk(_ m: NSMenu) {
            for item in m.items {
                if !item.keyEquivalent.isEmpty {
                    var mods: Mods = []
                    let f = item.keyEquivalentModifierMask
                    if f.contains(.command) { mods.insert(.command) }
                    if f.contains(.control) { mods.insert(.control) }
                    if f.contains(.option) { mods.insert(.option) }
                    if f.contains(.shift) { mods.insert(.shift) }
                    out.insert(Shortcut(item.keyEquivalent.lowercased(), mods))
                }
                if let sub = item.submenu { walk(sub) }
            }
        }
        if let menu { walk(menu) }
        return out
    }

    static func make(app: AppModel) -> KeyMonitor {
        KeyMonitor(
            context: { [weak app] in
                let r = NSApp.keyWindow?.firstResponder
                return KeyContext(capturing: KeyFocus.capturing(r), terminalFocused: KeyFocus.reserving(r), modalOpen: app?.overlay != nil, toastOpen: app?.toasts.rows.isEmpty == false)
            },
            menuChords: { menuShortcuts(NSApp.mainMenu) },
            controlReleased: { [weak app] in app?.controlReleased() },
            modifiersReleased: { [weak app] in app?.projectModifiersReleased() },
            overview: { [weak app] reverse in if reverse { app?.previousOverview() } else { app?.perform(.overview) } },
            command: { [weak app] in app?.perform($0) },
            dismissToast: { [weak app] in app?.dismissTopCoreToast() }
        )
    }
}
