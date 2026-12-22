import Foundation
import OrreryBridge

extension FilesModel {
    public var canOpenExternal: Bool { finder.channels != nil }

    public func openExternal() async {
        guard let path = openPath, let channels = finder.channels else { return }
        externalNote = nil
        let reply = await channels.call("ccm:open-path", [.string(path)])
        guard openPath == path else { return }
        switch reply {
        case .success(let v) where v.string == "ok": externalNote = nil
        case .success(let v) where v.string == "denied": externalNote = "files.external.denied"
        default: externalNote = "files.external.failed"
        }
    }
}
