import Foundation
import OrreryBridge
import OrreryUI

extension ReleaseBuildModel {
    public var canSend: Bool { app?.built?.kind == "apk" && !sending }

    public func requestSend() {
        guard canSend else { return }
        sendPending = app?.built
    }

    public func send() async {
        guard let built = sendPending, !sending else { return }
        sendPending = nil
        sending = true
        error = nil
        info = nil
        let r = await hub.call("ccm:release-send", [.object(["root": .string(root), "path": .string(built.path), "to": .string("phone"), "version": .string(built.version)])])
        sending = false
        switch r {
        case .success(let v) where v.flag("ok"): info = RunText.t("release.sent")
        case .success(let v): error = L.f("m5.rel.failed", v.opt("error") ?? v["error"]?.opt("code") ?? "failed")
        case .failure(let e): error = e.shown
        }
    }
}
