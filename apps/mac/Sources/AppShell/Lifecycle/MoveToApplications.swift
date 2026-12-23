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
    func runnable(_ url: URL) -> Bool
    func rename(_ from: URL, _ to: URL) -> Bool
    func copy(_ from: URL, _ to: URL) -> Bool
    func remove(_ url: URL)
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

    public static func runnableBundle(_ url: URL) -> Bool {
        let contents = url.appendingPathComponent("Contents")
        guard let data = try? Data(contentsOf: contents.appendingPathComponent("Info.plist")),
              let plist = try? PropertyListSerialization.propertyList(from: data, format: nil) as? [String: Any],
              let name = plist["CFBundleExecutable"] as? String, !name.isEmpty else { return false }
        let executable = contents.appendingPathComponent("MacOS").appendingPathComponent(name).path
        var isDirectory: ObjCBool = false
        guard FileManager.default.fileExists(atPath: executable, isDirectory: &isDirectory), !isDirectory.boolValue else { return false }
        return FileManager.default.isExecutableFile(atPath: executable)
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

    public static func stagedPath(_ target: URL, stamp: UInt64) -> URL {
        let stem = target.deletingPathExtension().lastPathComponent
        return target.deletingLastPathComponent().appendingPathComponent(".\(stem) \(stamp).app")
    }

    public static func offer(env: any MoveEnv, texts: MoveTexts, now: UInt64) -> URL? {
        guard shouldOffer(packaged: env.packaged, bundle: env.bundle, home: env.home, asked: env.markerExists), let bundle = env.bundle else { return nil }
        env.writeMarker()
        guard env.confirm(texts) else { return nil }
        let target = target(of: bundle)
        let staged = stagedPath(target, stamp: now)
        let trashed = trashPath(home: env.home, bundle: target, stamp: now)
        guard env.copy(bundle, staged) else {
            env.remove(staged)
            return nil
        }
        let replaces = env.exists(target)
        if replaces, !env.rename(target, trashed) {
            env.remove(staged)
            return nil
        }
        guard env.rename(staged, target) else {
            if replaces { _ = env.rename(trashed, target) }
            env.remove(staged)
            return nil
        }
        return target
    }

    public static func trashOriginal(env: any MoveEnv, now: UInt64) {
        guard let bundle = env.bundle, removableOriginal(bundle) else { return }
        _ = env.rename(bundle, trashPath(home: env.home, bundle: bundle, stamp: now))
    }
}
