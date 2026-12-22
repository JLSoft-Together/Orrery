import Foundation
import OrreryBridge
import OrreryUI

public struct InstallState: Sendable, Equatable {
    public var name: String?
    public var size: Int
    public var source: String?
    public var version: String
    public var missing: Bool
    public var running: Bool

    public init(_ v: JSONValue?) {
        name = v?["apk"]?["name"]?.string.flatMap { $0.isEmpty ? nil : $0 }
        size = v?["apk"]?["size"]?.int ?? 0
        source = v?["source"]?.string.flatMap { ["custom", "bundled", "release", "dev"].contains($0) ? $0 : nil }
        version = v?["version"]?.string ?? ""
        missing = v?["missing"]?.bool ?? false
        running = v?["running"]?.bool ?? false
    }

    public var file: String? {
        name.map { "\($0), \(String(format: "%.1f MB", Double(size) / 1_048_576))" }
    }
}

public struct InstallLive: Sendable, Equatable {
    public var links: [String]
    public var exp: Double

    static func parse(_ v: JSONValue) -> InstallLive? {
        guard let page = v["page"]?.string, !page.isEmpty, let port = v["port"]?.int, port > 0 else { return nil }
        let links = (v["addresses"]?.array ?? []).compactMap(\.string).map { a in
            a.contains(":") ? "http://[\(a)]:\(port)\(page)" : "http://\(a):\(port)\(page)"
        }
        return links.isEmpty ? nil : InstallLive(links: links, exp: v["exp"]?.number ?? 0)
    }
}

extension RemoteModel {
    static let install = "ccm:remote-install"

    public var installState: InstallState { InstallState(store.value(Self.install)) }

    static func installOp(_ op: String) -> [JSONValue] { [.object(["op": .string(op)])] }

    private func installCall(_ op: String) async -> JSONValue? {
        await desk.run(Self.install, Self.installOp(op), falseFails: true) { code in
            switch code {
            case "apk": SetupNote("m4b.install.err.apk")
            case "cancel": nil
            default: Self.failure(code)
            }
        }
    }

    public func startInstall() async {
        guard desk.idle else { return }
        installLive = nil
        let mine = desk.epoch
        guard let reply = await installCall("start"), mine == desk.epoch else { return }
        installLive = InstallLive.parse(reply)
        if installLive == nil { desk.say(SetupNote("m4b.install.err.noAddress")) }
    }

    public func stopInstall() async {
        installLive = nil
        _ = await desk.hub?.call(Self.install, Self.installOp("stop"))
    }

    public func pickInstallApk() async {
        await changeInstall("pick")
    }

    public func clearInstallApk() async {
        await changeInstall("clear")
    }

    private func changeInstall(_ op: String) async {
        guard desk.idle else { return }
        let mine = desk.epoch
        let reply = await installCall(op)
        guard mine == desk.epoch else { return }
        guard let reply else { return await store.fetch(Self.install) }
        installLive = nil
        store.put(Self.install, reply)
    }
}
