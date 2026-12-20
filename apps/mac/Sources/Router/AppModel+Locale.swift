import Foundation
import OSLog
import OrreryBridge
import OrreryUI

@MainActor
final class LocaleSync {
    static let maxRetries = 3
    static let log = Logger(subsystem: "dev.ccm.orrery", category: "locale")

    var sent: String?
    private(set) var failed = false
    private var retries = 0
    private var task: Task<Void, Never>?
    nonisolated(unsafe) private var observer: (any NSObjectProtocol)?

    deinit {
        if let observer { NotificationCenter.default.removeObserver(observer) }
    }

    func push(_ code: String, channel: String, hub: ChannelHub) {
        guard code != sent else { return }
        sent = code
        failed = false
        let prev = task
        prev?.cancel()
        task = Task { [weak self] in
            await prev?.value
            guard !Task.isCancelled else { return }
            let result = await hub.call(channel, [.string(code)])
            guard case .failure(let error) = result else { return }
            Self.log.error("ccm:locale \(code, privacy: .public) failed: \(String(describing: error), privacy: .public)")
            guard let self, self.sent == code else { return }
            self.sent = nil
            self.failed = true
        }
    }

    func takeRetry() -> Bool {
        guard failed, retries < Self.maxRetries else { return false }
        retries += 1
        failed = false
        return true
    }

    func observeSystem(_ onChange: @escaping @MainActor () -> Void) {
        guard observer == nil else { return }
        observer = NotificationCenter.default.addObserver(forName: NSLocale.currentLocaleDidChangeNotification, object: nil, queue: .main) { _ in
            MainActor.assumeIsolated { onChange() }
        }
    }

    func settle() async {
        await task?.value
    }
}

extension AppModel {
    static let localeChannel = "ccm:locale"

    func pushLocale() {
        localeSync.push(HostL10n.localeCode, channel: Self.localeChannel, hub: channels)
    }

    func startLocaleSync() {
        localeSync.observeSystem { [weak self] in
            guard L.language == .system else { return }
            self?.pushLocale()
        }
        pushLocale()
    }

    func retryLocaleIfFailed() {
        if localeSync.takeRetry() { pushLocale() }
    }
}
