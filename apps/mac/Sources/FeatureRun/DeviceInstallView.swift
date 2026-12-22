import SwiftUI
import OrreryBridge
import OrreryUI

struct DeviceInstallDialog: View {
    let model: DevicesModel
    let flow: InstallFlow

    var body: some View {
        DialogCard(.importFile, title: L.s("m5.install.title"), dismiss: { model.cancelInstall() }, size: .md, id: "device-install") {
            KitText(flow.targets.map { "\($0.name) (\($0.serial))" }.joined(separator: ", "), .small, tone: .secondary, lines: 3)
            switch flow.phase {
            case .picking, .analyzing:
                ShimmerRows(count: 3).frame(height: Size.row * 4)
            case .confirm, .running, .done:
                RunDialogScroll {
                    RunInfoRow(RunInfo(
                        id: "apk", title: flow.fileName, detail: [flow.package, flow.version].compactMap { $0 }.joined(separator: " "),
                        meta: flow.size.map(BuildFormat.bytes) ?? ""
                    ))
                    if flow.obb { InlineNote(L.s("m5.install.obb"), icon: .info) }
                    if !flow.skipped.isEmpty { InlineNote(L.f("m5.install.skipped", flow.skipped.joined(separator: ", ")), tone: .status(.waiting), icon: .waiting) }
                    if let p = flow.problem { InlineNote(p, tone: .status(.error), icon: .error) }
                    ForEach(flow.results) { r in
                        RunInfoRow(RunInfo(
                            id: r.id, title: r.target.name, detail: [r.error, r.note].compactMap { $0 }.joined(separator: " "),
                            look: r.error == nil ? .ok : .fail, status: L.s(r.error == nil ? "m5.install.ok" : "m5.install.failed")
                        )) {
                            if flow.canReinstall(r) {
                                KitButton(L.s("m12.reinstall.go"), icon: .trash, variant: .danger, id: "m12.reinstall.\(r.id)") { Task { await model.reinstall(r.id) } }
                            }
                        }
                    }
                    if flow.phase == .running { InlineNote(L.s("m5.install.running"), tone: .status(.working), icon: .working) }
                }
            }
            if flow.phase == .confirm { KitText(L.s("m5.install.hint"), .caption, tone: .tertiary, lines: 3) }
        } footer: {
            Spacer(minLength: 0)
            KitButton(L.s("action.close"), size: .md, disabled: flow.phase == .running) { model.cancelInstall() }
            if flow.phase == .confirm || flow.phase == .running {
                KitButton(L.s("m5.install.go"), icon: .importFile, variant: .primary, size: .md, disabled: !flow.canInstall) { Task { await model.confirmInstall() } }
            }
        }
    }
}
