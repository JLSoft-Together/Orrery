import Foundation
import OrreryBridge
import OrreryUI
import FeatureWorkspace

extension WorkspaceHooks {
    func with(closeTabs: @escaping ([String]) -> Void) -> WorkspaceHooks {
        var h = self
        h.closeTabs = closeTabs
        return h
    }

    func with(adopt: @escaping (PaneTab) -> Void) -> WorkspaceHooks {
        var h = self
        h.adopt = adopt
        return h
    }
}

extension AppModel {
    func presentConfirm(_ request: ConfirmRequest) {
        guard overlay == nil else {
            showToast(ToastItem(.info, title: L.s("confirm.busy"), seconds: 3))
            return
        }
        overlay = .confirm(request)
    }

    func requestClose(_ ids: [String]) {
        let tabs = workspace.layout.allTabs
        switch CloseFlow.plan(ids: ids, tabs: tabs, status: { [weak self] in self?.status(for: $0) }) {
        case .nothing: break
        case .remove(let live):
            gate(.close(live))
        case .ask(let live, let busy):
            let titles = busy.compactMap { id in tabs.first { $0.id == id }?.title }
            presentConfirm(ConfirmRequest(
                icon: .close, title: L.f(busy.count == 1 ? "ws.close.busy.title.one" : "ws.close.busy.title", busy.count), message: CloseFlow.listing(titles),
                confirmTitle: L.f(live.count == 1 ? "ws.close.busy.confirm.one" : "ws.close.busy.confirm", live.count), destructive: true
            ) { [weak self] in
                self?.overlay = nil
                self?.gate(.close(live))
            })
        }
    }
}
