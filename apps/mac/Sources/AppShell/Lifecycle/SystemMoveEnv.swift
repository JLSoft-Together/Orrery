import AppKit
import OrreryBridge

public struct SystemMoveEnv: MoveEnv {
    let dataDir: URL
    let confirmHook: @Sendable (MoveTexts) -> Bool

    public init(dataDir: URL, confirm: @escaping @Sendable (MoveTexts) -> Bool = SystemMoveEnv.alert) {
        self.dataDir = dataDir
        self.confirmHook = confirm
    }

    public var packaged: Bool {
        #if DEBUG
        false
        #else
        ProcessInfo.processInfo.environment["CCM_E2E_ISOLATED"] == nil
        #endif
    }

    public var home: URL { FileManager.default.homeDirectoryForCurrentUser }

    public var bundle: URL? {
        let url = Bundle.main.bundleURL
        return url.pathExtension == "app" ? url : nil
    }

    public var markerExists: Bool { FileManager.default.fileExists(atPath: dataDir.appendingPathComponent(MoveToApplications.marker).path) }

    public func writeMarker() {
        try? Data("1".utf8).write(to: dataDir.appendingPathComponent(MoveToApplications.marker))
    }

    public func confirm(_ texts: MoveTexts) -> Bool { confirmHook(texts) }

    public func exists(_ url: URL) -> Bool { FileManager.default.fileExists(atPath: url.path) }

    public func rename(_ from: URL, _ to: URL) -> Bool {
        (try? FileManager.default.moveItem(at: from, to: to)) != nil
    }

    public func copy(_ from: URL, _ to: URL) -> Bool {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: "/usr/bin/ditto")
        p.arguments = [from.path, to.path]
        p.standardInput = nil
        p.standardOutput = nil
        p.standardError = nil
        guard (try? p.run()) != nil else { return false }
        p.waitUntilExit()
        return p.terminationStatus == 0
    }

    public func relaunch(_ app: URL) {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: "/bin/sh")
        p.arguments = ["-c", "sleep 1; /usr/bin/open -n \"$0\"", app.path]
        try? p.run()
    }

    public static let alert: @Sendable (MoveTexts) -> Bool = { texts in
        MainHop.run {
            let a = NSAlert()
            a.messageText = texts.title
            a.informativeText = texts.detail
            a.addButton(withTitle: texts.confirm)
            a.addButton(withTitle: texts.later)
            return a.runModal() == .alertFirstButtonReturn
        }
    }
}
