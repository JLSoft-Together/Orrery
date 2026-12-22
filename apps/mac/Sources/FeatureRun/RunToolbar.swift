import SwiftUI
import OrreryUI

struct RunToolbar: View {
    let model: RunModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            HStack(spacing: Space.md) {
                button("m5.tool.config", .settings, .config)
                button("m5.tool.import", .importFile, .imports)
                button("m5.tool.emulators", .emulator, .emulators)
                Spacer(minLength: 0)
            }
            HStack(spacing: Space.md) {
                button("m5.tool.build", .check, .build)
                button("m5.tool.apk", .diff, .apk)
                button("m5.tool.check", .shield, .check)
                button("m5.tool.release", .run, .release)
                Spacer(minLength: 0)
            }
        }
    }

    private func button(_ key: String, _ icon: Icon, _ kind: RunSheetKind) -> some View {
        KitButton(L.s(key), icon: icon, disabled: !model.available, id: "run-tool-\(kind)") { model.open(kind) }
    }
}

struct RunSheetHost: View {
    let model: RunModel

    var body: some View {
        switch model.sheet {
        case .config(let m): RunConfigDialog(model: m)
        case .imports(let m): RunImportDialog(model: m) { model.closeSheet() }
        case .build(let m): BuildCheckDialog(model: m) { model.closeSheet() }
        case .apk(let m): ApkCompareDialog(model: m) { model.closeSheet() }
        case .check(let m): ReleaseCheckDialog(model: m) { model.closeSheet() }
        case .release(let m): ReleaseBuildDialog(model: m) { model.closeSheet() }
        case .emulators(let m): EmulatorDialog(model: m) { model.closeSheet() }
        case nil: EmptyView()
        }
    }
}
