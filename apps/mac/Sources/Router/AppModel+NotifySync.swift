import OrreryBridge
import OrreryUI
import FeatureNotify

extension AppModel {
    func mirrorNotifyPrefs() {
        guard let value = monitor.state.notify else { return }
        settings.prefs.mirrorNotify(value)
    }

    func syncNotifyPrefs() {
        let prefs = settings.prefs
        prefs.onNotifyChange = { [weak self] in self?.syncNotifyPrefs() }
        guard !monitor.isStale else { return prefs.forgetNotifySent() }
        if let patch = prefs.takeNotifyPatch() { monitor.send(.notifyUpdate(patch)) }
    }

    func syncPresence() {
        guard !monitor.isStale else { return }
        monitor.send(.presence(attentive: alerts.appActive(), locale: HostL10n.localeCode))
    }
}
