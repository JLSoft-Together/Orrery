import Foundation
import OrreryBridge
import FeatureGit
import FeatureNotify

extension AppModel {
    public func openTurnReview(_ ref: SessionRef) {
        guard ref.isLocal, let t = session(ref), let cwd = t.cwd, !cwd.isEmpty else { return }
        let model = CheckpointModel(core: CoreRepo(channels: HubChannels(channels), cwd: cwd))
        model.prefer = t.id
        model.mask = { NotificationText.mask($0) }
        model.unsaved = { [weak self] path in self?.editorDesk.unsaved(under: path) ?? false }
        overlay = .turnReview(model, name: NotificationText.mask(t.alias ?? t.title), cwd: cwd)
        Task { await model.load() }
    }

    public func closeTurnReview() {
        guard case .turnReview(let model, _, _) = overlay, !model.busy else { return }
        model.close()
        overlay = nil
    }
}
