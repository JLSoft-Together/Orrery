import Foundation

public enum CrashKind: String, Sendable {
    case crash, anr, flutterError
}

public struct CrashBlock: Sendable, Equatable {
    public var kind: CrashKind
    public var at: Double
    public var start: Int
    public var len: Int
    public var exception: String
    public var message: String
    public var causes: [(String, String)]
    public var frames: [CrashFrame]
    public var key: String

    public static func == (a: CrashBlock, b: CrashBlock) -> Bool {
        a.kind == b.kind && a.at == b.at && a.start == b.start && a.len == b.len && a.exception == b.exception
            && a.message == b.message && a.frames == b.frames && a.key == b.key
            && a.causes.map { "\($0.0)|\($0.1)" } == b.causes.map { "\($0.0)|\($0.1)" }
    }
}

public struct CrashGroup: Sendable, Equatable, Identifiable {
    public var key: String
    public var kind: CrashKind
    public var exception: String
    public var message: String
    public var count: Int
    public var firstIndex: Int
    public var lastIndex: Int
    public var firstAt: Double
    public var lastAt: Double

    public var id: String { key }
}

public enum Crash {
    static let blockMax = 400

    private static func key(_ kind: CrashKind, _ exception: String, _ frames: [CrashFrame]) -> String {
        let top = frames.prefix(3).map { "\($0.symbol)@\($0.file):\($0.line)" }
        return "\(kind.rawValue)|\(exception)|\(top.joined(separator: "|"))"
    }

    private static func android(_ rows: [LogRow], _ i: Int) -> (CrashBlock, Int) {
        let tag = rows[i].tag
        var frames: [CrashFrame] = []
        var causes: [(String, String)] = []
        var head: (String, String)?
        var j = i
        while j < rows.count, j - i < blockMax {
            let r = rows[j]
            if j > i, r.tag != tag || r.text.hasPrefix("FATAL EXCEPTION:") { break }
            j += 1
            if j - 1 == i || CrashParse.afterLabel(r.text, "Process: ") != nil || CrashParse.isMore(r.text) { continue }
            if let f = CrashParse.jvmFrame(r.text) {
                frames.append(f)
            } else if let c = CrashParse.afterLabel(r.text, "Caused by:") {
                causes.append(CrashParse.splitException(c))
            } else if head == nil, !r.text.trimmingCharacters(in: .whitespaces).isEmpty {
                head = CrashParse.splitException(r.text)
            }
        }
        let (exception, message) = head ?? ("FATAL EXCEPTION", "")
        let block = CrashBlock(kind: .crash, at: rows[i].at, start: i, len: j - i, exception: exception, message: message, causes: causes, frames: frames, key: key(.crash, exception, frames))
        return (block, j)
    }

    private static func anr(_ rows: [LogRow], _ i: Int) -> (CrashBlock, Int) {
        let tag = rows[i].tag
        var reason = ""
        var j = i + 1
        while j < rows.count, j - i < 40, rows[j].tag == tag, !rows[j].text.hasPrefix("ANR in ") {
            if reason.isEmpty, let r = CrashParse.afterLabel(rows[j].text, "Reason:") { reason = r.trimmingCharacters(in: .whitespaces) }
            j += 1
        }
        let who = rows[i].text.dropFirst("ANR in ".count).split(whereSeparator: \.isWhitespace).first.map(String.init) ?? ""
        let exception = "ANR in \(who)"
        let block = CrashBlock(kind: .anr, at: rows[i].at, start: i, len: j - i, exception: exception, message: reason, causes: [], frames: [], key: key(.anr, exception, []))
        return (block, j)
    }

    private static func flutterCaught(_ rows: [LogRow], _ i: Int, _ library: String) -> (CrashBlock, Int) {
        var frames: [CrashFrame] = []
        var exception = ""
        var message = ""
        var j = i + 1
        while j < rows.count, j - i < blockMax {
            let t = CrashParse.flutterText(rows[j])
            if CrashParse.flutterOpen(t) != nil { break }
            j += 1
            if CrashParse.isCloseRule(t) { break }
            if let f = CrashParse.dartFrame(t) {
                frames.append(f)
            } else if exception.isEmpty, let e = CrashParse.thrown(t) {
                exception = e
            } else if !exception.isEmpty, message.isEmpty, !t.trimmingCharacters(in: .whitespaces).isEmpty {
                message = t.trimmingCharacters(in: .whitespaces)
            }
        }
        if exception.isEmpty { exception = "Exception caught by \(library.lowercased())" }
        let block = CrashBlock(kind: .flutterError, at: rows[i].at, start: i, len: j - i, exception: exception, message: message, causes: [], frames: frames, key: key(.flutterError, exception, frames))
        return (block, j)
    }

    private static func flutterUnhandled(_ rows: [LogRow], _ i: Int, _ rest: String) -> (CrashBlock, Int) {
        var frames: [CrashFrame] = []
        let (exception, message) = CrashParse.splitException(rest)
        var j = i + 1
        while j < rows.count, j - i < blockMax {
            let t = CrashParse.flutterText(rows[j])
            if let f = CrashParse.dartFrame(t) {
                frames.append(f)
            } else if t.trimmingCharacters(in: .whitespaces) != "<asynchronous suspension>", !(frames.isEmpty && j - i <= 3) {
                break
            }
            j += 1
        }
        let block = CrashBlock(kind: .flutterError, at: rows[i].at, start: i, len: j - i, exception: exception, message: message, causes: [], frames: frames, key: key(.flutterError, exception, frames))
        return (block, j)
    }

    public static func blocks(_ lines: [RunLogLine]) -> [CrashBlock] {
        let rows = lines.map(CrashParse.row)
        var out: [CrashBlock] = []
        var i = 0
        while i < rows.count {
            let r = rows[i]
            var hit: (CrashBlock, Int)?
            if r.text.hasPrefix("FATAL EXCEPTION:"), r.tag == nil || r.tag == "AndroidRuntime" {
                hit = android(rows, i)
            } else if r.text.hasPrefix("ANR in "), let c = r.text.dropFirst("ANR in ".count).first, !c.isWhitespace {
                hit = anr(rows, i)
            } else {
                let t = CrashParse.flutterText(r)
                if let lib = CrashParse.flutterOpen(t) {
                    hit = flutterCaught(rows, i, lib)
                } else if let rest = CrashParse.unhandled(t) {
                    hit = flutterUnhandled(rows, i, rest)
                }
            }
            if let (b, end) = hit {
                out.append(b)
                i = max(end, i + 1)
            } else {
                i += 1
            }
        }
        return out
    }

    public static func group(_ blocks: [CrashBlock]) -> [CrashGroup] {
        var groups: [CrashGroup] = []
        for b in blocks {
            if let ix = groups.firstIndex(where: { $0.key == b.key }) {
                groups[ix].count += 1
                groups[ix].lastIndex = b.start
                groups[ix].lastAt = b.at
                groups[ix].message = b.message
            } else {
                groups.append(CrashGroup(key: b.key, kind: b.kind, exception: b.exception, message: b.message, count: 1, firstIndex: b.start, lastIndex: b.start, firstAt: b.at, lastAt: b.at))
            }
        }
        return groups.enumerated().sorted { a, b in
            a.element.lastAt != b.element.lastAt ? a.element.lastAt > b.element.lastAt : a.offset < b.offset
        }.map(\.element)
    }

    public static func prompt(_ g: CrashGroup, lines: [String]) -> String {
        var s = "App crashed (\(g.kind.rawValue), \(g.count)x): \(g.exception) \(g.message)\n"
        for l in lines.prefix(30) { s += l + "\n" }
        s += "Find the cause and fix it."
        return s
    }
}
