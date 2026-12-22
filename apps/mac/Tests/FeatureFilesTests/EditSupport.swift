import XCTest
import OrreryBridge
@testable import OrreryUI
@testable import FeatureFiles

final class DiskChannels: Channels, @unchecked Sendable {
    private let lock = NSLock()
    private var log: [(String, [JSONValue])] = []
    private var held: Set<String> = []
    private var parked: [String: [CheckedContinuation<Void, Never>]] = [:]
    private var forced: [String: [JSONValue]] = [:]
    private var broken: Set<String> = []
    var watchOk = true

    func hold(_ channel: String) { lock.withLock { _ = held.insert(channel) } }

    func release(_ channel: String) {
        let waiting = lock.withLock { () -> [CheckedContinuation<Void, Never>] in
            held.remove(channel)
            return parked.removeValue(forKey: channel) ?? []
        }
        for c in waiting { c.resume() }
    }

    func force(_ channel: String, _ replies: JSONValue...) { lock.withLock { forced[channel, default: []] += replies } }

    func cut(_ channel: String, _ on: Bool = true) { lock.withLock { if on { broken.insert(channel) } else { broken.remove(channel) } } }

    func args(_ channel: String) -> [[JSONValue]] { lock.withLock { log.filter { $0.0 == channel }.map(\.1) } }

    func count(_ channel: String) -> Int { args(channel).count }

    func parkedCount(_ channel: String) -> Int { lock.withLock { parked[channel]?.count ?? 0 } }

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        let (reply, dead) = lock.withLock { () -> (JSONValue?, Bool) in
            log.append((channel, args))
            var queue = forced[channel] ?? []
            let first = queue.isEmpty ? nil : queue.removeFirst()
            forced[channel] = queue
            return (first, broken.contains(channel))
        }
        let early = channel == "ccm:read-file" && reply == nil ? answer(channel, args) : nil
        await withCheckedContinuation { c in
            let wait = lock.withLock { () -> Bool in
                guard held.contains(channel) else { return false }
                parked[channel, default: []].append(c)
                return true
            }
            if !wait { c.resume() }
        }
        if dead { return .failure(.failed("cut")) }
        return .success(reply ?? early ?? answer(channel, args))
    }

    private func answer(_ channel: String, _ args: [JSONValue]) -> JSONValue {
        switch channel {
        case "ccm:read-file": read(args[0].string ?? "")
        case "ccm:file-write": write(args[0])
        case "ccm:create-entry": create(args[0])
        case "ccm:watch": .bool(watchOk)
        default: .bool(true)
        }
    }

    static func mtime(_ path: String) -> Double? {
        guard let d = try? FileManager.default.attributesOfItem(atPath: path)[.modificationDate] as? Date else { return nil }
        return (d.timeIntervalSince1970 * 1000).rounded()
    }

    private func read(_ path: String) -> JSONValue {
        guard let data = FileManager.default.contents(atPath: path), let m = Self.mtime(path) else { return .object(["kind": .string("missing")]) }
        return .object([
            "kind": .string("text"), "path": .string(path), "size": .number(Double(data.count)), "mtimeMs": .number(m),
            "text": .string(String(decoding: data, as: UTF8.self)),
        ])
    }

    private func write(_ o: JSONValue) -> JSONValue {
        func no(_ e: String) -> JSONValue { .object(["ok": .bool(false), "error": .string(e)]) }
        guard let path = o["path"]?.string, let text = o["text"]?.string else { return no("failed") }
        guard let now = Self.mtime(path) else { return no("missing") }
        if let want = o["expectedMtime"]?.number, abs(want - now) > 0.5 { return no("conflict") }
        TempDir.put(path, text, at: now + 1000)
        return .object(["ok": .bool(true), "path": .string(path), "mtimeMs": .number(Self.mtime(path) ?? 0), "size": .number(Double(text.utf8.count))])
    }

    private func create(_ o: JSONValue) -> JSONValue {
        let path = (o["parent"]?.string ?? "") + "/" + (o["name"]?.string ?? "")
        if FileManager.default.fileExists(atPath: path) { return .object(["ok": .bool(false), "error": .string("exists")]) }
        TempDir.put(path, "", at: 1_700_000_500_000)
        return .object(["ok": .bool(true)])
    }
}

enum TempDir {
    static func make() -> String {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-edit-\(UUID().uuidString)").path
        try? FileManager.default.createDirectory(atPath: dir, withIntermediateDirectories: true)
        return dir
    }

    static func put(_ path: String, _ text: String, at ms: Double) {
        FileManager.default.createFile(atPath: path, contents: Data(text.utf8))
        try? FileManager.default.setAttributes([.modificationDate: Date(timeIntervalSince1970: ms / 1000)], ofItemAtPath: path)
    }

    static func text(_ path: String) -> String? {
        FileManager.default.contents(atPath: path).map { String(decoding: $0, as: UTF8.self) }
    }
}

@MainActor
class EditCase: XCTestCase {
    var dir = ""
    var disk = DiskChannels()
    var hub = ChannelHub()
    var prefs = AutoSavePrefs()
    var desk: EditorDesk!
    var model: FilesModel!
    var path: String { dir + "/a.txt" }

    override func setUp() async throws {
        L.language = .en
        dir = TempDir.make()
        TempDir.put(path, "one\ntwo\n", at: 1_700_000_000_000)
        TempDir.put(dir + "/b.txt", "bee", at: 1_700_000_000_000)
        disk = DiskChannels()
        hub = ChannelHub(channels: disk)
        prefs = AutoSavePrefs()
        desk = EditorDesk(hub: hub) { [unowned self] in prefs }
        desk.reportRetry = .milliseconds(20)
        model = FilesModel(root: dir, source: LocalFileSource(), desk: desk)
    }

    override func tearDown() async throws {
        model.close()
        try? FileManager.default.removeItem(atPath: dir)
    }

    func until(_ what: String, file: StaticString = #filePath, line: UInt = #line, _ ok: () -> Bool) async {
        for _ in 0..<400 {
            if ok() { return }
            try? await Task.sleep(for: .milliseconds(5))
        }
        XCTFail("timeout: \(what)", file: file, line: line)
    }

    func settle() async { try? await Task.sleep(for: .milliseconds(40)) }

    @discardableResult
    func startEditing(_ m: FilesModel? = nil, _ p: String? = nil) async throws -> FileEdit {
        let m = m ?? model!
        await m.open(p ?? path)
        await m.startEdit()
        let e = try XCTUnwrap(m.edit)
        e.retryDelay = .milliseconds(5)
        await until("first check") { !e.checking }
        return e
    }

    func type(_ e: FileEdit, _ s: String) {
        e.editor.setCaret((e.editor.text as NSString).length)
        e.editor.core.textView.insertText(s, replacementRange: e.editor.core.textView.selectedRange())
    }

    func touch(_ text: String, at ms: Double = 1_700_000_100_000) {
        TempDir.put(path, text, at: ms)
        changed()
    }

    func changed(_ name: String = "a.txt") {
        hub.emit(ChannelEvent(name: ChannelEventBridge.previewChangedEvent, payload: .object(["root": .string(dir), "paths": .array([.string(dir + "/" + name)])])))
    }
}
