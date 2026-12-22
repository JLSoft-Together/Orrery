import Foundation
import OrreryBridge

enum DevTool: String, CaseIterable, Sendable {
    case jwt, base64, url, time, count, uuid
}

struct DevRow: Equatable, Sendable {
    var key: String
    var value: String

    init(_ key: String, _ value: String) {
        self.key = key
        self.value = value
    }
}

enum DevOutput: Equatable, Sendable {
    case rows([DevRow])
    case error(String)
    case empty
}

struct DevRng: Equatable, Sendable {
    private var state: UInt64

    init(seed: UInt64) {
        var z = seed &+ 0x9E37_79B9_7F4A_7C15
        z = (z ^ (z >> 30)) &* 0xBF58_476D_1CE4_E5B9
        z = (z ^ (z >> 27)) &* 0x94D0_49BB_1331_11EB
        state = (z ^ (z >> 31)) | 1
    }

    static func random() -> DevRng { DevRng(seed: UInt64.random(in: .min ... .max)) }

    mutating func next() -> UInt64 {
        var x = state
        x ^= x >> 12
        x ^= x << 25
        x ^= x >> 27
        state = x
        return x &* 0x2545_F491_4F6C_DD1D
    }
}

struct DevJwt: Equatable, Sendable {
    var header: JSONValue
    var payload: JSONValue
    var headerPretty: String
    var payloadPretty: String
    var signature: String
    var claims: [String]
    var expired: Bool?
    var notYetValid: Bool
}

enum DevJwtError: Error, Equatable {
    case empty, parts, base64, json
}

struct DevStamp: Equatable, Sendable {
    enum Unit: Equatable, Sendable { case seconds, millis, date }

    var ms: Int
    var unit: Unit
}

struct DevStampViews: Equatable, Sendable {
    var seconds: String
    var millis: String
    var iso: String
    var utc: String
    var local: String
}

struct DevCounts: Equatable, Sendable {
    var chars: Int
    var words: Int
    var lines: Int
    var bytes: Int
}

enum DevToolsCore {
    static let uuidMax = 100
    static let msThreshold = 1e11
    static let msLimit = 8.64e15
    private static let alphabet = Array("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".utf8)

    static func base64Encode(_ text: String, urlSafe: Bool) -> String {
        let bytes = Array(text.utf8)
        var out: [UInt8] = []
        out.reserveCapacity(bytes.count * 4 / 3 + 4)
        var i = 0
        while i < bytes.count {
            let chunk = bytes[i..<min(i + 3, bytes.count)]
            var n: UInt32 = 0
            for (k, b) in chunk.enumerated() { n |= UInt32(b) << (16 - 8 * k) }
            for k in 0..<4 {
                if k <= chunk.count {
                    out.append(alphabet[Int((n >> (18 - 6 * k)) & 63)])
                } else if !urlSafe {
                    out.append(UInt8(ascii: "="))
                }
            }
            i += 3
        }
        let text = String(decoding: out, as: UTF8.self)
        return urlSafe ? text.replacingOccurrences(of: "+", with: "-").replacingOccurrences(of: "/", with: "_") : text
    }

    static func base64Bytes(_ input: String) -> [UInt8]? {
        var clean: [UInt8] = []
        for scalar in input.unicodeScalars where !scalar.properties.isWhitespace {
            switch scalar {
            case "-": clean.append(UInt8(ascii: "+"))
            case "_": clean.append(UInt8(ascii: "/"))
            default:
                guard scalar.isASCII else { return nil }
                clean.append(UInt8(scalar.value))
            }
        }
        var bare = clean[...]
        while bare.last == UInt8(ascii: "=") { bare = bare.dropLast() }
        guard clean.count - bare.count <= 2, bare.count % 4 != 1 else { return nil }
        var out: [UInt8] = []
        out.reserveCapacity(bare.count * 3 / 4)
        var acc: UInt32 = 0
        var bits = 0
        for b in bare {
            guard let value = alphabet.firstIndex(of: b) else { return nil }
            acc = (acc << 6) | UInt32(value)
            bits += 6
            if bits >= 8 {
                bits -= 8
                out.append(UInt8(truncatingIfNeeded: acc >> bits))
                acc &= (1 << bits) - 1
            }
        }
        return out
    }

    static func base64Decode(_ input: String) -> String? {
        base64Bytes(input).flatMap { String(bytes: $0, encoding: .utf8) }
    }

    static func urlEncode(_ text: String) -> String {
        var out = ""
        for b in text.utf8 {
            let c = Character(UnicodeScalar(b))
            if (b < 128 && (c.isLetter || c.isNumber)) || "-_.!~*'()".utf8.contains(b) {
                out.append(c)
            } else {
                out += String(format: "%%%02X", b)
            }
        }
        return out
    }

    static func urlDecode(_ text: String, plusAsSpace: Bool) -> String? {
        let src = Array(text.utf8)
        var out: [UInt8] = []
        out.reserveCapacity(src.count)
        var i = 0
        while i < src.count {
            if src[i] == UInt8(ascii: "%") {
                guard i + 2 < src.count, let high = Character(UnicodeScalar(src[i + 1])).hexDigitValue,
                      let low = Character(UnicodeScalar(src[i + 2])).hexDigitValue else { return nil }
                out.append(UInt8(high * 16 + low))
                i += 3
            } else {
                out.append(plusAsSpace && src[i] == UInt8(ascii: "+") ? UInt8(ascii: " ") : src[i])
                i += 1
            }
        }
        return String(bytes: out, encoding: .utf8)
    }

    private static func part(_ text: Substring) -> Result<JSONValue, DevJwtError> {
        guard let decoded = base64Decode(String(text)) else { return .failure(.base64) }
        guard let value = JSONValue.parse(decoded) else { return .failure(.json) }
        return .success(value)
    }

    static func decodeJwt(_ input: String, now: Int) -> Result<DevJwt, DevJwtError> {
        var token = input.trimmingCharacters(in: .whitespacesAndNewlines)
        if token.count > 6, token.prefix(6).lowercased() == "bearer", token.dropFirst(6).first?.isWhitespace == true {
            token = String(token.dropFirst(6).drop(while: \.isWhitespace))
        }
        guard !token.isEmpty else { return .failure(.empty) }
        let parts = token.split(separator: ".", omittingEmptySubsequences: false)
        guard parts.count == 3, !parts[0].isEmpty, !parts[1].isEmpty else { return .failure(.parts) }
        let header: JSONValue
        let payload: JSONValue
        switch part(parts[0]) {
        case .success(let v): header = v
        case .failure(let e): return .failure(e)
        }
        switch part(parts[1]) {
        case .success(let v): payload = v
        case .failure(let e): return .failure(e)
        }
        guard header.object != nil else { return .failure(.json) }
        var times: [String: Double] = [:]
        for claim in ["exp", "iat", "nbf"] {
            if case .number(let n)? = payload[claim] { times[claim] = n }
        }
        let at = Double(now)
        return .success(DevJwt(
            header: header, payload: payload, headerPretty: pretty(header), payloadPretty: pretty(payload), signature: String(parts[2]),
            claims: ["exp", "iat", "nbf"].filter { times[$0] != nil },
            expired: times["exp"].map { $0 <= at }, notYetValid: times["nbf"].map { $0 > at } ?? false
        ))
    }

    static func pretty(_ value: JSONValue, indent: Int = 0) -> String {
        let pad = String(repeating: "  ", count: indent + 1)
        let close = String(repeating: "  ", count: indent)
        switch value {
        case .null: return "null"
        case .bool(let b): return b ? "true" : "false"
        case .number(let n): return n == n.rounded() && abs(n) < 9e15 ? String(Int(n)) : String(n)
        case .string(let s): return quoted(s)
        case .array(let a):
            guard !a.isEmpty else { return "[]" }
            return "[\n" + a.map { pad + pretty($0, indent: indent + 1) }.joined(separator: ",\n") + "\n\(close)]"
        case .object(let o):
            guard !o.isEmpty else { return "{}" }
            return "{\n" + o.keys.sorted().map { "\(pad)\(quoted($0)): \(pretty(o[$0] ?? .null, indent: indent + 1))" }.joined(separator: ",\n") + "\n\(close)}"
        }
    }

    private static func quoted(_ text: String) -> String {
        var out = "\""
        for c in text.unicodeScalars {
            switch c {
            case "\"": out += "\\\""
            case "\\": out += "\\\\"
            case "\n": out += "\\n"
            case "\r": out += "\\r"
            case "\t": out += "\\t"
            default:
                if c.value < 0x20 { out += String(format: "\\u%04x", c.value) } else { out.unicodeScalars.append(c) }
            }
        }
        return out + "\""
    }

    static func parseStamp(_ input: String, zone: TimeZone) -> DevStamp? {
        let s = input.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !s.isEmpty else { return nil }
        if s.allSatisfy({ ($0.isASCII && $0.isNumber) || ".-+".contains($0) }), let n = Double(s) {
            let unit: DevStamp.Unit = abs(n) >= msThreshold ? .millis : .seconds
            let ms = unit == .millis ? n : n * 1000
            return abs(ms) <= msLimit ? DevStamp(ms: Int(ms.rounded()), unit: unit) : nil
        }
        let pattern = /^(\d{4})-(\d{2})-(\d{2})(?:[Tt ](\d{2}):(\d{2})(?::(\d{2})(?:\.(\d{1,9}))?)?)?(?:([Zz])|([+-])(\d{2}):?(\d{2}))?$/
        guard let m = s.wholeMatch(of: pattern) else { return nil }
        let hasTime = m.4 != nil
        var offset: Int?
        if m.8 != nil { offset = 0 }
        if let sign = m.9, let h = m.10.flatMap({ Int($0) }), let min = m.11.flatMap({ Int($0) }) {
            offset = (sign == "-" ? -1 : 1) * (h * 3600 + min * 60)
        }
        guard hasTime || offset == nil else { return nil }
        guard let target = offset.flatMap({ TimeZone(secondsFromGMT: $0) }) ?? (hasTime ? zone : TimeZone(secondsFromGMT: 0)) else { return nil }
        var calendar = Calendar(identifier: .gregorian)
        calendar.timeZone = target
        var parts = DateComponents()
        parts.year = Int(m.1)
        parts.month = Int(m.2)
        parts.day = Int(m.3)
        parts.hour = m.4.flatMap { Int($0) } ?? 0
        parts.minute = m.5.flatMap { Int($0) } ?? 0
        parts.second = m.6.flatMap { Int($0) } ?? 0
        guard (1...12).contains(parts.month ?? 0), (0...23).contains(parts.hour ?? -1), (0...59).contains(parts.minute ?? -1), (0...59).contains(parts.second ?? -1),
              let date = calendar.date(from: parts), calendar.component(.day, from: date) == parts.day else { return nil }
        let fraction = m.7.map { Double("0." + $0) ?? 0 } ?? 0
        return DevStamp(ms: Int(date.timeIntervalSince1970) * 1000 + Int(fraction * 1000), unit: .date)
    }

    static func stampViews(_ ms: Int, zone: TimeZone) -> DevStampViews? {
        guard abs(Double(ms)) <= msLimit else { return nil }
        let seconds = Int((Double(ms) / 1000).rounded(.down))
        let millis = ms - seconds * 1000
        let date = Date(timeIntervalSince1970: Double(seconds))
        func text(_ format: String, _ tz: TimeZone) -> String {
            let f = DateFormatter()
            f.locale = Locale(identifier: "en_US_POSIX")
            f.calendar = Calendar(identifier: .gregorian)
            f.timeZone = tz
            f.dateFormat = format
            return f.string(from: date)
        }
        let utc = TimeZone(secondsFromGMT: 0) ?? zone
        return DevStampViews(
            seconds: String(seconds), millis: String(ms),
            iso: text("yyyy-MM-dd'T'HH:mm:ss", utc) + String(format: ".%03dZ", millis),
            utc: text("yyyy-MM-dd HH:mm:ss 'UTC'", utc),
            local: text("yyyy-MM-dd HH:mm:ss xxx", zone) + " (\(zone.identifier))"
        )
    }

    static func count(_ text: String) -> DevCounts {
        let scalars = text.unicodeScalars
        var lines = 0
        var previous: Unicode.Scalar?
        for c in scalars {
            if c == "\r" || (c == "\n" && previous != "\r") { lines += 1 }
            previous = c
        }
        if !text.isEmpty { lines += 1 }
        return DevCounts(chars: scalars.count, words: scalars.split(whereSeparator: \.properties.isWhitespace).count, lines: lines, bytes: text.utf8.count)
    }

    private static func format(_ bytes: [UInt8], version: UInt8) -> String {
        var b = bytes
        b[6] = (b[6] & 0x0f) | version
        b[8] = (b[8] & 0x3f) | 0x80
        let h = b.map { String(format: "%02x", $0) }.joined()
        let at = { (from: Int, to: Int) in String(h.dropFirst(from).prefix(to - from)) }
        return "\(at(0, 8))-\(at(8, 12))-\(at(12, 16))-\(at(16, 20))-\(at(20, 32))"
    }

    private static func random(_ rng: inout DevRng) -> [UInt8] {
        let a = rng.next()
        let b = rng.next()
        return (0..<16).map { i in UInt8(truncatingIfNeeded: (i < 8 ? a : b) >> (8 * (i % 8))) }
    }

    static func uuidV4(_ rng: inout DevRng) -> String {
        format(random(&rng), version: 0x40)
    }

    static func uuidV7(_ rng: inout DevRng, unixMs: UInt64) -> String {
        var b = random(&rng)
        for i in 0..<6 { b[i] = UInt8(truncatingIfNeeded: unixMs >> (8 * (5 - i))) }
        return format(b, version: 0x70)
    }

    static func uuids(_ n: Int, v7: Bool, rng: inout DevRng, unixMs: UInt64) -> [String] {
        (0..<min(max(n, 1), uuidMax)).map { _ in v7 ? uuidV7(&rng, unixMs: unixMs) : uuidV4(&rng) }
    }

    static func outputs(_ tool: DevTool, _ input: String, decode: Bool, now: Int, zone: TimeZone, rng: inout DevRng) -> DevOutput {
        let s = input.trimmingCharacters(in: .whitespacesAndNewlines)
        if s.isEmpty, tool != .uuid, tool != .time { return .empty }
        switch tool {
        case .jwt:
            guard case .success(let j) = decodeJwt(s, now: now) else { return .error("devtools.jwt.invalid") }
            let state = j.notYetValid ? "devtools.jwt.notYet" : j.expired.map { $0 ? "devtools.jwt.expired" : "devtools.jwt.valid" } ?? "devtools.jwt.noExp"
            return .rows([DevRow("devtools.jwt.header", j.headerPretty), DevRow("devtools.jwt.payload", j.payloadPretty), DevRow("devtools.jwt.state", state)])
        case .base64:
            guard decode else {
                return .rows([DevRow("devtools.b64.std", base64Encode(input, urlSafe: false)), DevRow("devtools.b64.url", base64Encode(input, urlSafe: true))])
            }
            return base64Decode(s).map { .rows([DevRow("devtools.out.text", $0)]) } ?? .error("devtools.b64.invalid")
        case .url:
            guard decode else { return .rows([DevRow("devtools.out.encoded", urlEncode(input))]) }
            return urlDecode(s, plusAsSpace: true).map { .rows([DevRow("devtools.out.text", $0)]) } ?? .error("devtools.url.invalid")
        case .time:
            let ms = s.isEmpty ? now * 1000 : parseStamp(s, zone: zone)?.ms
            guard let v = ms.flatMap({ stampViews($0, zone: zone) }) else { return .error("devtools.time.invalid") }
            return .rows([
                DevRow("devtools.time.seconds", v.seconds), DevRow("devtools.time.millis", v.millis), DevRow("devtools.time.iso", v.iso),
                DevRow("devtools.time.utc", v.utc), DevRow("devtools.time.local", v.local),
            ])
        case .count:
            let c = count(input)
            return .rows([
                DevRow("devtools.count.chars", String(c.chars)), DevRow("devtools.count.words", String(c.words)),
                DevRow("devtools.count.lines", String(c.lines)), DevRow("devtools.count.bytes", String(c.bytes)),
            ])
        case .uuid:
            let list = uuids(Int(s) ?? 5, v7: decode, rng: &rng, unixMs: UInt64(max(now, 0)) * 1000)
            return .rows([DevRow("devtools.uuid.list", list.joined(separator: "\n"))])
        }
    }
}
