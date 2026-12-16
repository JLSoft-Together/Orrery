import AppKit
@preconcurrency import OrreryFFI

public final class MacEffects: UiEffectsCallback {
    let hooks: MacUiHooks

    public init(hooks: MacUiHooks) {
        self.hooks = hooks
    }

    public func focusWindow() { MainHop.post(hooks.show) }

    public func revealPane(paneKey: String, focus: Bool) {
        MainHop.post { [hooks] in
            hooks.show()
            hooks.revealPane(paneKey, focus)
        }
    }

    public func workspaceChanged(rev: UInt64) {
        MainHop.post { [hooks] in hooks.workspaceChanged(rev) }
    }

    public func openDialog(dialog: NativeDialogDto) {
        switch dialog {
        case .settings: MainHop.post(hooks.settings)
        case .about: MainHop.post(hooks.about)
        case .confirm(let req): MainHop.post { [hooks] in _ = hooks.confirm(req) }
        }
    }
}
