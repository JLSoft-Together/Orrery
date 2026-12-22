import SwiftUI
import OrreryUI

struct RunToolbar: View {
    let model: RunModel

    var body: some View {
        HStack(spacing: Space.md) {
            button("m5.tool.config", .settings, .config)
            button("m5.tool.emulators", .emulator, .emulators)
            KitMenuButton(L.s("run.menu.build"), icon: .tool, disabled: !model.available, entries: [
                entry("m5.tool.build", .check, .build),
                entry("m5.tool.apk", .diff, .apk),
                entry("m5.tool.check", .shield, .check),
                entry("m5.tool.release", .run, .release, separator: true),
                entry("run.tools.shots", .emulator, .shots, separator: true),
            ])
            KitMenuButton(L.s("run.menu.project"), icon: .folder, disabled: !model.available, entries: [
                entry("m5.tool.import", .importFile, .imports),
                entry("run.tc.title", .tool, .toolchain, separator: true),
                entry("run.scripts.title", .terminal, .scripts),
                entry("run.libs.title", .devtools, .libs),
                entry("run.envf.title", .shield, .env),
                entry("run.i18n.title", .globe, .i18n),
            ])
            Spacer(minLength: 0)
        }
    }

    private func button(_ key: String, _ icon: Icon, _ kind: RunSheetKind) -> some View {
        KitButton(L.s(key), icon: icon, disabled: !model.available, id: "run-tool-\(kind)") { model.open(kind) }
    }

    private func entry(_ key: String, _ icon: Icon, _ kind: RunSheetKind, separator: Bool = false) -> MenuEntry {
        MenuEntry(id: "run-tool-\(kind)", title: L.s(key), icon: icon, separatorBefore: separator) { model.open(kind) }
    }
}

struct RunSheetHost: View {
    let model: RunModel
    var actions = RunActions()

    var body: some View {
        switch model.sheet {
        case .config(let m): RunConfigDialog(model: m)
        case .imports(let m): RunImportDialog(model: m) { model.closeSheet() }
        case .build(let m): BuildCheckDialog(model: m) { model.closeSheet() }
        case .apk(let m): ApkCompareDialog(model: m) { model.closeSheet() }
        case .check(let m): ReleaseCheckDialog(model: m) { model.closeSheet() }
        case .release(let m): ReleaseBuildDialog(model: m) { model.closeSheet() }
        case .emulators(let m): EmulatorDialog(model: m) { model.closeSheet() }
        case .toolchain(let m): ToolchainDialog(model: m) { model.closeSheet() }
        case .scripts(let m): ScriptsDialog(model: m, actions: actions) { model.closeSheet() }
        case .libs(let m): LibsDialog(model: m, actions: actions) { model.closeSheet() }
        case .env(let m): EnvDialog(model: m, actions: actions) { model.closeSheet() }
        case .i18n(let m): I18nDialog(model: m, actions: actions) { model.closeSheet() }
        case .shots(let m): ShotsDialog(model: m, actions: actions) { model.closeSheet() }
        case nil: EmptyView()
        }
    }
}
