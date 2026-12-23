import AppKit
import OrreryBridge

enum LinkHandlerPolicy {
    static let scheme = "agent-monitor"
    static let devBundleId = "dev.ccm.orrery.shell"

    static func shouldRegister(channel: String, isDev: Bool, current: URL?, own: URL) -> Bool {
        if isDev { return false }
        if let current, current.standardizedFileURL.path == own.standardizedFileURL.path { return false }
        if channel == "stable" { return true }
        return current == nil
    }

    static func isDev(bundleId: String?, bundleURL: URL) -> Bool {
        bundleId == devBundleId || bundleURL.pathExtension != "app"
    }
}

@MainActor
enum LinkHandlerRegistrar {
    static func registerIfNeeded(
        channel: String = InstancePolicy.channel,
        bundle: Bundle = .main,
        workspace: NSWorkspace = .shared
    ) {
        guard let probe = URL(string: "\(LinkHandlerPolicy.scheme)://") else { return }
        let own = bundle.bundleURL
        let dev = CoreEnv.identity != .real || LinkHandlerPolicy.isDev(bundleId: bundle.bundleIdentifier, bundleURL: own)
        let current = workspace.urlForApplication(toOpen: probe)
        guard LinkHandlerPolicy.shouldRegister(channel: channel, isDev: dev, current: current, own: own) else { return }
        workspace.setDefaultApplication(at: own, toOpenURLsWithScheme: LinkHandlerPolicy.scheme) { error in
            if error != nil { CoreLog.line("warn", "default link handler not set") }
        }
    }
}
