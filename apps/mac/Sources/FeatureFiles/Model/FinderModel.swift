import Foundation
import Observation
import OrreryBridge

public enum NavTab: String, Sendable, CaseIterable {
    case tree, search, todo, outline
}

public struct FindMatch: Sendable, Equatable {
    public var path: String
    public var line: Int
    public var text: String
    public var tag: String?
}

public struct FindRow: Sendable, Equatable, Identifiable {
    public var id: Int
    public var path: String
    public var match: FindMatch?
    public var count = 0
}

public enum FindPhase: Sendable, Equatable {
    case idle, busy, done
    case failed(String)
}

public struct FindResult: Sendable, Equatable {
    public var matches: [FindMatch] = []
    public var truncated = false
    public var skippedLarge = 0
}

@MainActor
@Observable
public final class FinderModel {
    public nonisolated static let tags = ["TODO", "FIXME", "HACK", "XXX"]
    public static let textMax = 500

    public var text = ""
    public var caseSensitive = false
    public var word = false
    public var regex = false
    public private(set) var phase = FindPhase.idle
    public private(set) var rows: [FindRow] = []
    public private(set) var result = FindResult()
    public private(set) var tag: String?
    public private(set) var todo = false
    public private(set) var collapsed: Set<String> = []
    @ObservationIgnored let root: String
    @ObservationIgnored let channels: (any Channels)?
    @ObservationIgnored let limit: Int
    @ObservationIgnored private var token = 0
    @ObservationIgnored private var running: String?

    public init(root: String, channels: (any Channels)?, limit: Int) {
        self.root = root
        self.channels = channels
        self.limit = limit
    }

    public var files: Int { Set(result.matches.map(\.path)).count }

    public func search() async {
        todo = false
        let q = text
        guard !q.isEmpty, q.utf16.count <= Self.textMax, !q.contains(where: \.isNewline) else {
            clear()
            if !q.isEmpty { phase = .failed("m8.find.err.query") }
            return
        }
        await run(q, regex: regex, caseSensitive: caseSensitive, word: word)
    }

    public func scanTodos() async {
        todo = true
        tag = nil
        await run(Self.tags.joined(separator: "|"), regex: true, caseSensitive: true, word: true)
    }

    public func lookUp(word name: String, definition: Bool) async {
        text = definition ? CodeOutline.declarationQuery(name) : name
        regex = definition
        caseSensitive = true
        word = !definition
        await search()
    }

    public func cancel() {
        token += 1
        stopRunning()
        if phase == .busy { phase = .idle }
    }

    private func stopRunning() {
        guard let id = running, let channels else { return }
        running = nil
        let root = root
        Task { _ = await channels.call("ccm:search", [.object(["dir": .string(root), "query": .object(["cancel": .bool(true), "run": .string(id)])])]) }
    }

    public func clear() {
        token += 1
        stopRunning()
        phase = .idle
        result = FindResult()
        rows = []
        collapsed = []
    }

    public func pick(tag next: String?) {
        tag = next
        rebuild()
    }

    public func toggle(_ path: String) {
        if collapsed.remove(path) == nil { collapsed.insert(path) }
        rebuild()
    }

    private func rebuild() {
        rows = Self.rows(result.matches, tag: tag, collapsed: collapsed)
    }

    private func run(_ q: String, regex: Bool, caseSensitive: Bool, word: Bool) async {
        clear()
        let mine = token
        guard let channels else {
            phase = .failed("m8.find.err.unavailable")
            return
        }
        phase = .busy
        let id = UUID().uuidString
        running = id
        let query: [String: JSONValue] = ["q": .string(q), "regex": .bool(regex), "caseSensitive": .bool(caseSensitive), "word": .bool(word), "run": .string(id)]
        let reply = await CoreRepo(channels: channels, cwd: root).call("ccm:search", [.object(["dir": .string(root), "query": .object(query)])])
        guard mine == token else { return }
        running = nil
        guard case .success(let v) = reply else {
            phase = .failed("m8.find.err.unavailable")
            return
        }
        guard v["ok"]?.bool == true else {
            let code = v["error"]?.string ?? ""
            phase = code == "cancelled" ? .idle : .failed(Self.errorKey(code))
            return
        }
        let root = root, limit = limit, tagged = todo
        let built = await Task.detached(priority: .userInitiated) { () -> (FindResult, [FindRow]) in
            let result = Self.parse(v, root: root, limit: limit, tagged: tagged)
            return (result, Self.rows(result.matches, tag: nil, collapsed: []))
        }.value
        guard mine == token else { return }
        result = built.0
        rows = built.1
        phase = .done
    }

    static func errorKey(_ code: String) -> String {
        switch code {
        case "bad-query": "m8.find.err.query"
        case "not-repo": "m8.find.err.notRepo"
        case "no-git": "m8.find.err.noGit"
        case "denied": "m8.find.err.denied"
        default: "m8.find.err.failed"
        }
    }

    nonisolated static func parse(_ v: JSONValue, root: String, limit: Int, tagged: Bool) -> FindResult {
        var out = FindResult()
        out.truncated = v["truncated"]?.bool ?? false
        var large: [String: Bool] = [:]
        for m in v["matches"]?.array ?? [] {
            guard let path = m["path"]?.string, let line = m["line"]?.int, let text = m["text"]?.string else { continue }
            let tooBig = large[path] ?? {
                let attrs = try? FileManager.default.attributesOfItem(atPath: (root as NSString).appendingPathComponent(path))
                return ((attrs?[.size] as? NSNumber)?.intValue ?? 0) > limit
            }()
            large[path] = tooBig
            if tooBig { continue }
            var tag: String?
            if tagged {
                tag = Self.tag(of: text, column: m["col"]?.int ?? 1)
                if tag == nil { continue }
            }
            out.matches.append(FindMatch(path: path, line: line, text: text, tag: tag))
        }
        out.skippedLarge = large.values.filter { $0 }.count
        return out
    }

    nonisolated static func tag(of text: String, column: Int) -> String? {
        let units = Array(text.utf16)
        let at = String(decoding: units.dropFirst(max(min(column - 1, units.count), 0)), as: UTF16.self)
        func isWord(_ c: Character?) -> Bool { c.map { $0.isASCII && ($0.isLetter || $0.isNumber || $0 == "_") } ?? false }
        for t in tags where at.hasPrefix(t) && !isWord(at.dropFirst(t.count).first) { return t }
        var from = text.startIndex
        while from < text.endIndex {
            for t in tags where text[from...].hasPrefix(t) {
                let before = from > text.startIndex ? text[text.index(before: from)] : nil
                if !isWord(before), !isWord(text[from...].dropFirst(t.count).first) { return t }
            }
            from = text.index(after: from)
        }
        return nil
    }

    nonisolated static func rows(_ matches: [FindMatch], tag: String?, collapsed: Set<String>) -> [FindRow] {
        let shown = tag == nil ? matches : matches.filter { $0.tag == tag }
        var order: [String] = []
        var groups: [String: [FindMatch]] = [:]
        for m in shown {
            if groups[m.path] == nil { order.append(m.path) }
            groups[m.path, default: []].append(m)
        }
        var out: [FindRow] = []
        for path in order {
            let list = groups[path] ?? []
            out.append(FindRow(id: out.count, path: path, count: list.count))
            if collapsed.contains(path) { continue }
            for m in list { out.append(FindRow(id: out.count, path: path, match: m)) }
        }
        return out
    }
}
