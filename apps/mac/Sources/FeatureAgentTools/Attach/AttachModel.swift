import AppKit
import Foundation
import Observation
import OrreryBridge
import OrreryUI

@MainActor
@Observable
public final class AttachModel {
    public static let maxItems = 50

    public private(set) var items: [String] = []
    public private(set) var sent: Set<String> = []
    public private(set) var picked: Set<String> = []
    public private(set) var picking = false
    public private(set) var note: String?
    @ObservationIgnored public var insert: (@MainActor (String) -> Void)?
    @ObservationIgnored public var canInsert: @MainActor () -> Bool = { false }
    @ObservationIgnored var clipboard: @MainActor () -> Data? = AttachModel.pasteboardImage
    @ObservationIgnored var clipboardFiles: @MainActor () -> [String] = AttachModel.pasteboardFiles
    @ObservationIgnored let dir: URL
    @ObservationIgnored private let hub: ChannelHub

    public init(hub: ChannelHub, dir: URL = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-attach", isDirectory: true)) {
        self.hub = hub
        self.dir = dir
    }

    var chosen: [String] { picked.isEmpty ? items : items.filter(picked.contains) }

    static func quote(_ path: String) -> String {
        if path.range(of: "^[A-Za-z0-9_@%+=:,./-]+$", options: .regularExpression) != nil { return path }
        return "'" + path.replacingOccurrences(of: "'", with: "'\\''") + "'"
    }

    var insertText: String { chosen.map(Self.quote).joined(separator: " ") }

    @discardableResult
    func add(_ paths: [String]) -> Int {
        let before = items.count
        for p in paths where items.count < Self.maxItems && !items.contains(p) {
            items.append(p)
        }
        return items.count - before
    }

    private func addNoted(_ paths: [String]) {
        note = L.f("agent.attach.added", add(paths))
    }

    public func drop(_ urls: [URL]) -> Bool {
        let paths = DropPaths.extract(urls)
        guard !paths.isEmpty else { return false }
        addNoted(paths)
        return true
    }

    public func pick() async {
        guard !picking else { return }
        picking = true
        let reply = await hub.call("ccm:pick-files")
        picking = false
        switch reply {
        case .success(let v): addNoted((v.array ?? []).compactMap(\.string))
        case .failure(let e): note = L.s(e.key) + (e.detail.isEmpty ? "" : " " + e.detail)
        }
    }

    public func paste() {
        let files = clipboardFiles()
        guard files.isEmpty else {
            addNoted(files)
            return
        }
        guard items.count < Self.maxItems, let data = clipboard() else {
            note = L.s("agent.attach.noImage")
            return
        }
        let url = dir.appendingPathComponent("paste-\(UUID().uuidString.prefix(8).lowercased()).png")
        do {
            try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
            try data.write(to: url, options: .atomic)
        } catch {
            note = L.s("agent.attach.saveFailed")
            return
        }
        add([url.path])
        note = L.s("agent.attach.pasted")
    }

    public func toggle(_ path: String) {
        if picked.remove(path) == nil { picked.insert(path) }
    }

    public func remove(_ path: String) {
        items.removeAll { $0 == path }
        picked.remove(path)
        sent.remove(path)
    }

    public func clearSent() {
        items.removeAll(where: sent.contains)
        picked.subtract(sent)
        sent = []
    }

    public func send() {
        guard !items.isEmpty, canInsert(), let insert else { return }
        let paths = chosen
        insert(insertText)
        sent.formUnion(paths)
    }

    static func pasteboardFiles() -> [String] {
        let urls = NSPasteboard.general.readObjects(forClasses: [NSURL.self], options: [.urlReadingFileURLsOnly: true]) as? [URL] ?? []
        return DropPaths.extract(urls)
    }

    static func pasteboardImage() -> Data? {
        let board = NSPasteboard.general
        if let png = board.data(forType: .png) { return png }
        guard let tiff = board.data(forType: .tiff), let rep = NSBitmapImageRep(data: tiff) else { return nil }
        return rep.representation(using: .png, properties: [:])
    }
}
