import OrreryBridge

extension AppModel {
    func syncNotifyPrefs() {
        let prefs = settings.prefs
        prefs.onNotifyChange = { [weak self] in self?.syncNotifyPrefs() }
        guard !monitor.isStale else { return prefs.forgetNotifySent() }
        if let patch = prefs.takeNotifyPatch() { monitor.send(.notifyUpdate(patch)) }
    }
}
