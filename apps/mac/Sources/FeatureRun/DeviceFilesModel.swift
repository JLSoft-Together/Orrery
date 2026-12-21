import Foundation
import Observation
import OrreryBridge

struct FsEntry: Equatable, Identifiable {
    var name: String
    var kind: String
    var size: Double?
    var modified: String?
    var target: String?
    var id: String { name }
    var isDir: Bool { kind == "dir" }
}

struct FsListing: Equatable {
    var path: String
    var entries: [FsEntry]
    var skipped: Int
}

enum FsScope: String, CaseIterable, Hashable {
    case sdcard, app
}

struct FsListed: Equatable {
    var scope: FsScope
    var pkg: String
    var path: String

    var arg: JSONValue {
        scope == .sdcard ? .object(["kind": .string("sdcard")]) : .object(["kind": .string("app"), "pkg": .string(pkg)])
    }
}

@MainActor
@Observable
public final class DeviceFilesModel {
    enum Pending: Equatable {
        case delete(FsEntry)
    }

    let id: String
    @ObservationIgnored let hub: ChannelHub
    @ObservationIgnored let defaults: UserDefaults
    @ObservationIgnored private var gen = 0
    var state: ToolLoad<FsListing> = .idle
    var scope: FsScope = .sdcard
    public var pkg: String {
        didSet {
            guard oldValue != pkg, scope == .app else { return }
            gen += 1
            pending = nil
            listed = nil
            state = .idle
            path = root
        }
    }
    internal(set) var listed: FsListed?
    public private(set) var path = "/sdcard"
    public var newFolder = ""
    public internal(set) var working = false
    public private(set) var actionError: String?
    var pending: Pending?
    var transfer: TransferProgress?
    var transferNote: ToolNote?
    var pulledLocal: String?
    var pendingDrop: [String]?
    @ObservationIgnored var listener: UUID?

    public init(id: String, hub: ChannelHub, defaults: UserDefaults = .standard) {
        self.id = id
        self.hub = hub
        self.defaults = defaults
        pkg = PkgRule.remembered(defaults)
    }

    public var pkgReady: Bool { scope == .sdcard || PkgRule.isValid(pkg) }
    public var root: String { scope == .sdcard ? "/sdcard" : "/" }
    public var atRoot: Bool { path == root }
    public var folderNameValid: Bool { Self.validName(newFolder) }
    public var writable: Bool { listed != nil && state.value != nil && !state.isLoading }

    func switchScope(_ s: FsScope) async {
        guard s != scope else { return }
        gen += 1
        scope = s
        path = root
        state = .idle
        listed = nil
        pending = nil
        actionError = nil
        if pkgReady { await load() }
    }

    public func load() async {
        guard pkgReady else { return }
        gen += 1
        let g = gen
        let target = FsListed(scope: scope, pkg: pkg, path: path)
        state = .loading
        listed = nil
        pending = nil
        actionError = nil
        if scope == .app { PkgRule.remember(pkg, defaults) }
        let r = DeviceToolCall.outcome(await hub.call("ccm:devfs-list", [.string(id), target.arg, .string(path)]))
        guard g == gen else { return }
        switch r {
        case .failure(let f): state = .failed(f.text)
        case .success(let v):
            state = .ready(Self.listing(v))
            listed = target
        }
    }

    func open(_ e: FsEntry) async {
        guard e.isDir else { return }
        path = Self.join(path, e.name)
        await load()
    }

    public func up() async {
        guard !atRoot else { return }
        path = Self.parent(path, root: root)
        await load()
    }

    public func makeFolder() async {
        guard folderNameValid, !working, writable, let l = listed else { return }
        let name = newFolder.trimmingCharacters(in: .whitespaces)
        await write("ccm:devfs-mkdir", [.string(id), l.arg, .string(l.path), .string(name)])
        if actionError == nil { newFolder = "" }
    }

    func delete(_ e: FsEntry) async {
        pending = .delete(e)
        await confirm()
    }

    func confirm() async {
        guard let p = pending else { return }
        pending = nil
        guard writable, let l = listed else { return }
        switch p {
        case .delete(let e):
            await write("ccm:devfs-delete", [.string(id), l.arg, .string(Self.join(l.path, e.name)), .bool(e.isDir)])
        }
    }

    private func write(_ channel: String, _ args: [JSONValue]) async {
        guard !working else { return }
        working = true
        actionError = nil
        let r = DeviceToolCall.outcome(await hub.call(channel, args))
        working = false
        switch r {
        case .failure(let f): actionError = f.text
        case .success: await load()
        }
    }

    static func validName(_ s: String) -> Bool {
        let t = s.trimmingCharacters(in: .whitespaces)
        return !t.isEmpty && t.count <= 255 && t != "." && t != ".." && !t.contains(where: { "/\0\n\r".contains($0) })
    }

    static func join(_ dir: String, _ name: String) -> String {
        dir == "/" ? "/" + name : dir + "/" + name
    }

    static func parent(_ path: String, root: String) -> String {
        guard path != root, let i = path.lastIndex(of: "/") else { return root }
        let p = String(path[..<i])
        if p.isEmpty { return "/" }
        if root != "/", !(p == root || p.hasPrefix(root + "/")) { return root }
        return p
    }

    static func listing(_ v: JSONValue) -> FsListing {
        let entries = v.objects("entries").map {
            FsEntry(name: $0.text("name"), kind: $0.text("kind"), size: $0.optNum("size"), modified: $0.opt("modified"), target: $0.opt("target"))
        }
        let sorted = entries.sorted { a, b in
            if a.isDir != b.isDir { return a.isDir }
            return a.name.localizedStandardCompare(b.name) == .orderedAscending
        }
        return FsListing(path: v.text("path"), entries: sorted, skipped: ToolInt.count(v.num("skipped")))
    }
}
