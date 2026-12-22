import Foundation
import OrreryBridge

enum TeleTime {
    static let step = 30

    static func valid(_ t: String) -> Bool {
        let p = t.split(separator: ":", omittingEmptySubsequences: false)
        guard p.count == 2, p.allSatisfy({ $0.count == 2 }), let h = Int(p[0]), let m = Int(p[1]) else { return false }
        return (0..<24).contains(h) && (0..<60).contains(m)
    }

    static func shift(_ t: String, _ delta: Int) -> String {
        let p = t.split(separator: ":").map { Int($0) ?? 0 }
        let total = (((p.first ?? 0) * 60 + (p.last ?? 0) + delta) % 1440 + 1440) % 1440
        return String(format: "%02d:%02d", total / 60, total % 60)
    }

    static func shift(_ t: String, _ delta: Int, avoiding other: String) -> String {
        let next = shift(t, delta)
        return next == other ? shift(next, delta) : next
    }
}

public struct TeleQuiet: Sendable, Equatable {
    public var enabled: Bool
    public var from: String
    public var to: String

    init?(_ v: JSONValue?) {
        guard let on = v?["enabled"]?.bool, let from = v?["from"]?.string, let to = v?["to"]?.string, TeleTime.valid(from), TeleTime.valid(to) else { return nil }
        enabled = on
        self.from = from
        self.to = to
    }

    var json: JSONValue { .object(["quiet": .object(["enabled": .bool(enabled), "from": .string(from), "to": .string(to)])]) }
}

public struct TeleSummary: Sendable, Equatable {
    public var enabled: Bool
    public var at: String

    init?(_ v: JSONValue?) {
        guard let on = v?["enabled"]?.bool, let at = v?["at"]?.string, TeleTime.valid(at) else { return nil }
        enabled = on
        self.at = at
    }

    var json: JSONValue { .object(["summary": .object(["enabled": .bool(enabled), "at": .string(at)])]) }
}

public struct TeleBrief: Sendable, Equatable {
    public static let choices = [0, 1, 2, 4]

    public var morning: Bool
    public var hours: Int

    init?(_ v: JSONValue?) {
        guard let morning = v?["morning"]?.bool, let hours = v?["hours"]?.int, Self.choices.contains(hours) else { return nil }
        self.morning = morning
        self.hours = hours
    }

    var json: JSONValue { .object(["brief": .object(["morning": .bool(morning), "hours": .number(Double(hours))])]) }
}

public struct TeleTemplate: Sendable, Equatable, Identifiable {
    public static let max = 8
    public static let labelMax = 24
    public static let textMax = 200

    public var id: String
    public var label: String
    public var text: String

    init(id: String, label: String, text: String) {
        self.id = id
        self.label = label
        self.text = text
    }

    init?(_ v: JSONValue) {
        guard let id = v["id"]?.string, let label = v["label"]?.string, let text = v["text"]?.string else { return nil }
        self.init(id: id, label: label, text: text)
    }

    private static func control(_ s: Unicode.Scalar) -> Bool {
        switch s.value {
        case 0...0x1f, 0x7f...0x9f, 0x200b...0x200f, 0x202a...0x202e, 0x2066...0x2069: true
        default: false
        }
    }

    static func cleanLabel(_ s: String) -> String {
        var out = String.UnicodeScalarView()
        for c in s.unicodeScalars { out.append(control(c) ? " " : c) }
        return String(out).split(whereSeparator: \.isWhitespace).joined(separator: " ")
    }

    static func cleanText(_ s: String) -> String {
        let flat = s.replacingOccurrences(of: "\r\n", with: "\n").replacingOccurrences(of: "\r", with: "\n")
        var out = String.UnicodeScalarView()
        for c in flat.unicodeScalars where c == "\n" || !control(c) { out.append(c) }
        return String(out).trimmingCharacters(in: .whitespacesAndNewlines)
    }

    static func json(_ list: [TeleTemplate]) -> JSONValue {
        .object(["templates": .array(list.map { .object(["id": .string($0.id), "label": .string($0.label), "text": .string($0.text)]) })])
    }
}

extension TelegramModel {
    private func patch(_ json: JSONValue) async {
        await change(Self.set, [json])
    }

    public func setQuiet(_ q: TeleQuiet) async { await patch(q.json) }

    public func setSummary(_ s: TeleSummary) async { await patch(s.json) }

    public func setBrief(_ b: TeleBrief) async { await patch(b.json) }

    public func addTemplate() async {
        guard desk.idle, let list = current.templates else { return }
        guard list.count < TeleTemplate.max else { return desk.say(SetupNote("m4b.tele.tpl.err.full")) }
        let label = TeleTemplate.cleanLabel(templateLabel)
        let text = TeleTemplate.cleanText(templateText)
        guard (1...TeleTemplate.labelMax).contains(label.unicodeScalars.count) else { return desk.say(SetupNote("m4b.tele.tpl.err.label")) }
        guard (1...TeleTemplate.textMax).contains(text.unicodeScalars.count) else { return desk.say(SetupNote("m4b.tele.tpl.err.text")) }
        var n = 1
        while list.contains(where: { $0.id == "t\(n)" }) { n += 1 }
        if await change(Self.set, [TeleTemplate.json(list + [TeleTemplate(id: "t\(n)", label: label, text: text)])]) {
            templateLabel = ""
            templateText = ""
        }
    }

    public func removeTemplate(_ id: String) async {
        guard desk.idle, let list = current.templates else { return }
        await patch(TeleTemplate.json(list.filter { $0.id != id }))
    }
}
