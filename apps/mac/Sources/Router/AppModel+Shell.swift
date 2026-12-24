import Foundation
import OrreryBridge
import OrreryUI
import FeatureRail
import FeatureWorkspace

extension AppModel {
    public var shell: ShellChrome { ShellChrome.shared }

    func performShell(_ command: CommandId) {
        switch command {
        case .toggleRail: rail.toggleRail()
        case .filterRail:
            if rail.railHidden { rail.toggleRail() }
            rail.focusFilter()
        case .shareMode: toggleShare()
        case .sideRight: toggleSideRight()
        default: break
        }
    }

    public func toggleShare() {
        shell.share.toggle()
        let on = shell.share.on
        showToast(ToastItem(on ? .shareOn : .read, title: L.s(on ? "share.toast.on" : "share.toast.off")))
    }

    public func mergeSession(_ source: SessionRef, into target: SessionRef) {
        guard rail.dropVerdict(source: source, target: target) != .reject else { return rejectDrop() }
        openSession(target)
        guard let group = workspace.layout.focusedGroup?.id else { return rejectDrop() }
        workspace.dropExternal(.session(source), onto: group, zone: "center")
    }

    func rejectDrop() {
        showToast(ToastItem(.info, title: L.s("drop.rejected"), tone: .status(.waiting), seconds: 4))
    }

    public func railProjectMenu(_ ref: SessionRef) -> [MenuEntry] {
        var out = projectMenu(ref)
        out += folderEntries(ref)
        out += notifyLevelEntries(ref)
        guard let id = rail.projectId(of: ref) else { return out }
        out.append(MenuEntry(id: "moveUp", title: L.s("rail.project.moveUp"), icon: .up, shortcut: Shortcut("↑", .option), disabled: !rail.canShiftProject(id, by: -1), separatorBefore: true) { [weak self] in
            self?.rail.shiftProject(id, by: -1)
        })
        out.append(MenuEntry(id: "moveDown", title: L.s("rail.project.moveDown"), icon: .down, shortcut: Shortcut("↓", .option), disabled: !rail.canShiftProject(id, by: 1)) { [weak self] in
            self?.rail.shiftProject(id, by: 1)
        })
        return out
    }
}
