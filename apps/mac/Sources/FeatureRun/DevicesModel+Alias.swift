import Foundation
import OrreryBridge

extension DevicesModel {
    public func beginRename(_ id: String) {
        guard available, let d = snap.value?.devices.first(where: { $0.id == id }) else { return }
        renaming = id
        renameText = d.alias ?? ""
    }

    public func cancelRename() {
        renaming = nil
        renameText = ""
    }

    public func commitRename() async {
        guard let id = renaming else { return }
        let text = renameText
        cancelRename()
        let before = snap.value?.devices.first(where: { $0.id == id })?.alias ?? ""
        guard text.trimmingCharacters(in: .whitespacesAndNewlines) != before else { return }
        await rowCall("ccm:dev-alias", DevicesDTO.aliasArgs(id, text), [id])
    }
}
