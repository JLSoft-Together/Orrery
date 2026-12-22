import Foundation
import OrreryBridge
import OrreryUI

extension InstallFlow {
    static let reinstallable: Set<String> = ["signature", "downgrade"]
    static let afterRemoval: Set<String> = ["signature", "storage", "abi", "downgrade", "restricted", "other"]

    public func canReinstall(_ r: Result) -> Bool {
        phase == .done && package != nil && !Self.isBundle(path) && r.code.map(Self.reinstallable.contains) == true
    }
}

extension DevicesModel {
    public func reinstall(_ serial: String) async {
        guard let flow = install, let old = flow.results.first(where: { $0.target.serial == serial }), flow.canReinstall(old), let package = flow.package else { return }
        install?.phase = .running
        let reply = await hub.call("ccm:dev-reinstall", [.string(serial), .string(package), .string(flow.path)])
        guard install?.token == flow.token, let i = install?.results.firstIndex(where: { $0.target.serial == serial }) else { return }
        var next = old
        next.note = nil
        switch reply {
        case .success(let v) where v.flag("ok"):
            next.error = nil
            next.code = nil
        case .success(let v):
            let code = v.opt("error") ?? ""
            let detail = v.opt("detail").map { String($0.prefix(200)) } ?? ""
            let reason = [L.s(InstallFlow.errorKey(code)), detail].filter { !$0.isEmpty }.joined(separator: " ")
            switch code {
            case "cancelled":
                next.note = L.s("m12.reinstall.cancelled")
            case "uninstall-failed":
                next.error = [L.f("m12.reinstall.kept", package), detail].filter { !$0.isEmpty }.joined(separator: " ")
            case let c where InstallFlow.afterRemoval.contains(c):
                next.error = L.f("m12.reinstall.removed", package, old.target.name, reason)
                next.code = nil
            default:
                next.error = L.f("m12.reinstall.unknown", package, old.target.name, reason)
                next.code = nil
            }
        case .failure(let e):
            next.error = L.f("m12.reinstall.unknown", package, old.target.name, e.shown)
            next.code = nil
        }
        install?.results[i] = next
        install?.phase = .done
        await reload()
    }
}
