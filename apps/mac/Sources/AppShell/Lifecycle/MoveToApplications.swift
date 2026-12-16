import Foundation

public struct MoveTexts: Sendable {
    public var title: String
    public var detail: String
    public var confirm: String
    public var later: String

    public init(title: String, detail: String, confirm: String, later: String) {
        self.title = title
        self.detail = detail
        self.confirm = confirm
        self.later = later
    }
}

public protocol MoveEnv: Sendable {
    var packaged: Bool { get }
    var home: URL { get }
    var bundle: URL? { get }
    var markerExists: Bool { get }
    func writeMarker()
    func confirm(_ texts: MoveTexts) -> Bool
    func exists(_ url: URL) -> Bool
    func rename(_ from: URL, _ to: URL) -> Bool
    func copy(_ from: URL, _ to: URL) -> Bool
    func relaunch(_ app: URL)
}

public enum MoveToApplications {
    public static let marker = "move-to-applications-asked"

    public static func inApplications(_ bundle: URL, home: URL?) -> Bool {
        let parent = bundle.deletingLastPathComponent().path
        if parent == "/Applications" { return true }
        if let home { return parent == home.appendingPathComponent("Applications").path }
        return false
    }

    public static func shouldOffer(packaged: Bool, bundle: URL?, home: URL?, asked: Bool) -> Bool {
        guard packaged, !asked, let bundle else { return false }
        return !inApplications(bundle, home: home)
    }

    public static func target(of bundle: URL) -> URL {
        URL(fileURLWithPath: "/Applications").appendingPathComponent(bundle.lastPathComponent)
    }

    public static func removableOriginal(_ bundle: URL) -> Bool {
        let s = bundle.path
        return !s.hasPrefix("/Volumes/") && !s.contains("/AppTranslocation/")
    }

    public static func trashPath(home: URL, bundle: URL, stamp: UInt64) -> URL {
        let stem = bundle.deletingPathExtension().lastPathComponent
        return home.appendingPathComponent(".Trash").appendingPathComponent("\(stem) \(stamp).app")
    }

    @discardableResult
    public static func offer(env: any MoveEnv, texts: MoveTexts, now: UInt64) -> Bool {
        guard shouldOffer(packaged: env.packaged, bundle: env.bundle, home: env.home, asked: env.markerExists), let bundle = env.bundle else { return false }
        let target = target(of: bundle)
        env.writeMarker()
        guard env.confirm(texts) else { return false }
        if env.exists(target) {
            guard env.rename(target, trashPath(home: env.home, bundle: target, stamp: now)) else { return false }
        }
        guard env.copy(bundle, target) else { return false }
        if removableOriginal(bundle) {
            _ = env.rename(bundle, trashPath(home: env.home, bundle: bundle, stamp: now + 1))
        }
        env.relaunch(target)
        return true
    }
}
