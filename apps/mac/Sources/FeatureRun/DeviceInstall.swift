import Foundation
import OrreryBridge
import OrreryUI

public struct InstallTarget: Equatable, Sendable {
    public var serial: String
    public var name: String
}

public struct InstallFlow: Equatable, Sendable {
    public enum Phase: Equatable, Sendable { case picking, analyzing, confirm, running, done }

    public struct Result: Equatable, Sendable, Identifiable {
        public var target: InstallTarget
        public var error: String?
        public var code: String? = nil
        public var note: String? = nil
        public var id: String { target.serial }
    }

    public var token: Int
    public var targets: [InstallTarget]
    public var phase: Phase = .picking
    public var path = ""
    public var package: String?
    public var version: String?
    public var size: Double?
    public var skipped: [String] = []
    public var obb = false
    public var problem: String?
    public var results: [Result] = []

    public var fileName: String { (path as NSString).lastPathComponent }
    public var canInstall: Bool { phase == .confirm && problem == nil && package != nil }
    public var failed: Int { results.filter { $0.error != nil }.count }

    static func isBundle(_ path: String) -> Bool {
        ["xapk", "apks", "apkm"].contains((path as NSString).pathExtension.lowercased())
    }

    public static func errorKey(_ code: String) -> String {
        let known = [
            "unauthorized", "offline", "restricted", "signature", "storage", "abi", "downgrade", "timeout", "bad-bundle", "unsafe-bundle",
            "encrypted", "too-large", "no-split", "obb-failed", "asset-pack", "disk-full", "adb-missing",
        ]
        return "m5.install.err.\(known.contains(code) ? code : "other")"
    }
}

extension DevicesModel {
    public var installTargets: [InstallTarget] {
        shownRows.filter { isSelected($0.key) }.compactMap { r in
            guard let adb = r.adb, adb.online, adb.state == "ready" else { return nil }
            return InstallTarget(serial: adb.id, name: r.name)
        }
    }

    private func flowIs(_ token: Int) -> Bool { install?.token == token }

    public func startInstall() async {
        let targets = installTargets
        guard available, install == nil, !targets.isEmpty else { return }
        installToken += 1
        let token = installToken
        install = InstallFlow(token: token, targets: targets)
        note = nil
        let picked = await hub.call("ccm:apk-pick", [.null])
        guard flowIs(token) else { return }
        switch picked {
        case .success(let v):
            guard let path = v.string else { install = nil; return }
            install?.path = path
            install?.phase = .analyzing
            await analyze(path, token: token)
        case .failure(let e):
            install = nil
            note = e.shown
        }
    }

    private func analyze(_ path: String, token: Int) async {
        let bundle = InstallFlow.isBundle(path)
        let r = await hub.call(bundle ? "ccm:dev-bundle-info" : "ccm:apk-analyze", [bundle ? .string(path) : .object(["path": .string(path)])])
        guard flowIs(token), var flow = install else { return }
        switch r {
        case .success(let v) where v.flag("ok"):
            let manifest = bundle ? v : (v["report"]?["manifest"] ?? .null)
            flow.package = manifest.opt("pkg")
            flow.version = manifest.opt("versionName")
            flow.size = bundle ? v.optNum("fileSize") : v["report"]?.optNum("fileSize")
            flow.obb = v.flag("obb")
            flow.skipped = v.strings("skipped")
            if flow.package == nil { flow.problem = L.s("m5.install.noPackage") }
        case .success(let v):
            flow.problem = L.s(InstallFlow.errorKey(v.opt("error") ?? "other"))
        case .failure(let e):
            flow.problem = e.shown
        }
        flow.phase = .confirm
        install = flow
    }

    public func cancelInstall() {
        if install?.phase != .running { install = nil }
    }

    public func confirmInstall() async {
        guard let flow = install, flow.canInstall else { return }
        install?.phase = .running
        install?.results = []
        for target in flow.targets {
            let r = await hub.call("ccm:dev-install", [.string(target.serial), .string(flow.path)])
            guard flowIs(flow.token) else { return }
            var error: String?
            var code: String?
            switch r {
            case .success(let v) where v.flag("ok"):
                for name in v.strings("skipped") where install?.skipped.contains(name) == false { install?.skipped.append(name) }
            case .success(let v):
                code = v.opt("error")
                var text = L.s(InstallFlow.errorKey(code ?? "other"))
                if let d = v.opt("detail"), !d.isEmpty { text += " " + String(d.prefix(200)) }
                error = text
            case .failure(let e):
                error = e.shown
            }
            install?.results.append(.init(target: target, error: error, code: code))
        }
        install?.phase = .done
        await reload()
    }
}
