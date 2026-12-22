import XCTest
import OrreryBridge
@testable import FeatureAgentTools

final class DevToolsTests: XCTestCase {
    private typealias T = DevToolsCore
    private let utc = TimeZone(identifier: "UTC")!

    private func jwt(_ header: String, _ payload: String, _ sig: String) -> String {
        "\(T.base64Encode(header, urlSafe: true)).\(T.base64Encode(payload, urlSafe: true)).\(sig)"
    }

    func testBase64Codec() {
        for s in ["", "a", "hello world", "Tiếng Việt có dấu", "😀 emoji 𝄞", "ab\u{0}c"] {
            XCTAssertEqual(T.base64Decode(T.base64Encode(s, urlSafe: false)), s)
            XCTAssertEqual(T.base64Decode(T.base64Encode(s, urlSafe: true)), s)
        }
        for (plain, encoded) in [("foobar", "Zm9vYmFy"), ("fo", "Zm8="), ("é", "w6k="), (">>>???", "Pj4+Pz8/")] {
            XCTAssertEqual(T.base64Encode(plain, urlSafe: false), encoded)
        }
        XCTAssertEqual(T.base64Encode(">>>???", urlSafe: true), "Pj4-Pz8_")
        XCTAssertEqual(T.base64Encode("fo", urlSafe: true), "Zm8")
        XCTAssertEqual(T.base64Decode("Pj4-Pz8_"), ">>>???")
        XCTAssertEqual(T.base64Decode("Pj4+Pz8/"), ">>>???")
        XCTAssertEqual(T.base64Decode("Zm8"), "fo")
        XCTAssertEqual(T.base64Decode(" Zm9v\nYmFy "), "foobar")
        for bad in ["a$b", "Zm9vY", "Zm=9v", "/w=="] { XCTAssertNil(T.base64Decode(bad), bad) }
        XCTAssertEqual(T.base64Bytes("/w=="), [255])
        let big = String(repeating: "x", count: 200_000)
        XCTAssertEqual(T.base64Decode(T.base64Encode(big, urlSafe: false)), big)
    }

    func testUrlCodec() {
        XCTAssertEqual(DevTool.allCases.map(\.rawValue), ["jwt", "base64", "url", "time", "count", "uuid"])
        XCTAssertEqual(T.urlEncode("a b&c=d/é?"), "a%20b%26c%3Dd%2F%C3%A9%3F")
        XCTAssertEqual(T.urlEncode("-_.!~*'()"), "-_.!~*'()")
        XCTAssertEqual(T.urlDecode("a%20b%26c%3Dd%2F%C3%A9%3F", plusAsSpace: false), "a b&c=d/é?")
        XCTAssertEqual(T.urlDecode("a+b", plusAsSpace: false), "a+b")
        XCTAssertEqual(T.urlDecode("a+b", plusAsSpace: true), "a b")
        for bad in ["%E0%A4%A", "%", "%+1", "%FF"] { XCTAssertNil(T.urlDecode(bad, plusAsSpace: false), bad) }
    }

    func testJwtDecodesAndFlags() throws {
        let h = #"{"alg":"HS256"}"#
        let full = jwt(h, #"{"name":"Đoàn","iat":1700000000,"exp":1900000000,"nbf":1700000000}"#, "c2ln")
        let j = try T.decodeJwt(full, now: 1_800_000_000).get()
        XCTAssertEqual(j.header["alg"]?.string, "HS256")
        XCTAssertEqual(j.payload["name"]?.string, "Đoàn")
        XCTAssertEqual(j.signature, "c2ln")
        XCTAssertEqual(j.claims, ["exp", "iat", "nbf"])
        XCTAssertEqual(j.expired, false)
        XCTAssertFalse(j.notYetValid)
        XCTAssertTrue(j.headerPretty.contains("\n  \"alg\""))
        func at(_ p: String) throws -> DevJwt { try T.decodeJwt(jwt(h, p, "x"), now: 1_800_000_000).get() }
        XCTAssertEqual(try at(#"{"exp":1700000000}"#).expired, true)
        XCTAssertEqual(try at(#"{"exp":1800000000}"#).expired, true)
        let future = try at(#"{"nbf":1900000000}"#)
        XCTAssertTrue(future.notYetValid)
        XCTAssertNil(future.expired)
        XCTAssertTrue(try at(#"{"exp":"1900000000"}"#).claims.isEmpty)
        XCTAssertEqual(try at("[1,2]").payload, JSONValue.parse("[1,2]"))
        XCTAssertEqual(try T.decodeJwt("  Bearer \(jwt(h, #"{"a":1}"#, ""))\n", now: 0).get().payload["a"]?.int, 1)
    }

    func testJwtErrors() {
        func failure(_ text: String) -> DevJwtError? {
            if case .failure(let e) = T.decodeJwt(text, now: 0) { return e }
            return nil
        }
        XCTAssertEqual(failure("   "), .empty)
        for text in ["a.b", "a.b.c.d", ".b.c"] { XCTAssertEqual(failure(text), .parts, text) }
        XCTAssertEqual(failure("a$.b.c"), .base64)
        XCTAssertEqual(failure(jwt("not json", "{}", "x")), .json)
        XCTAssertEqual(failure(jwt("[1]", "{}", "x")), .json)
        XCTAssertEqual(T.pretty(JSONValue.parse(#"{"a":[1]}"#)!), "{\n  \"a\": [\n    1\n  ]\n}")
    }

    func testStampsAndViews() {
        let vn = TimeZone(identifier: "Asia/Ho_Chi_Minh")!
        func s(_ x: String) -> DevStamp? { T.parseStamp(x, zone: vn) }
        XCTAssertEqual(s("1700000000"), DevStamp(ms: 1_700_000_000_000, unit: .seconds))
        XCTAssertEqual(s("1700000000123"), DevStamp(ms: 1_700_000_000_123, unit: .millis))
        XCTAssertEqual(s(" 0 ")?.ms, 0)
        XCTAssertEqual(s("-86400")?.ms, -86_400_000)
        XCTAssertEqual(s("1700000000.5")?.ms, 1_700_000_000_500)
        XCTAssertEqual(s("2023-11-14T22:13:20Z"), DevStamp(ms: 1_700_000_000_000, unit: .date))
        XCTAssertEqual(s("2023-11-14T22:13:20.000+07:00")?.ms, 1_700_000_000_000 - 7 * 3_600_000)
        XCTAssertEqual(s("2023-11-15 05:13:20")?.ms, 1_700_000_000_000)
        XCTAssertEqual(s("2023-11-14")?.ms, 1_699_920_000_000)
        for bad in ["", "soon", "99999999999999999999", "2023-02-30", "2023-13-01"] { XCTAssertNil(s(bad), bad) }
        let v = T.stampViews(1_700_000_000_123, zone: vn)
        XCTAssertEqual(v?.seconds, "1700000000")
        XCTAssertEqual(v?.millis, "1700000000123")
        XCTAssertEqual(v?.iso, "2023-11-14T22:13:20.123Z")
        XCTAssertEqual(v?.utc, "2023-11-14 22:13:20 UTC")
        XCTAssertEqual(v?.local, "2023-11-15 05:13:20 +07:00 (Asia/Ho_Chi_Minh)")
        XCTAssertEqual(T.stampViews(-1, zone: utc)?.seconds, "-1")
    }

    func testCounts() {
        XCTAssertEqual(T.count(""), DevCounts(chars: 0, words: 0, lines: 0, bytes: 0))
        XCTAssertEqual(T.count("😀"), DevCounts(chars: 1, words: 1, lines: 1, bytes: 4))
        XCTAssertEqual(T.count("Việt"), DevCounts(chars: 4, words: 1, lines: 1, bytes: 6))
        XCTAssertEqual(T.count("a\nb\r\nc\rd"), DevCounts(chars: 8, words: 4, lines: 4, bytes: 8))
        XCTAssertEqual(T.count("one  two\tthree\n").words, 3)
        XCTAssertEqual(T.count("one  two\tthree\n").lines, 2)
        XCTAssertEqual(T.count("   ").words, 0)
    }

    func testUuidShapesAndClamp() {
        var rng = DevRng(seed: 7)
        let list = T.uuids(5, v7: false, rng: &rng, unixMs: 0)
        for u in list {
            let c = Array(u)
            XCTAssertEqual(u.count, 36)
            XCTAssertEqual(c[14], "4")
            XCTAssertTrue("89ab".contains(c[19]))
        }
        XCTAssertEqual(Set(list).count, 5)
        XCTAssertEqual(T.uuids(0, v7: false, rng: &rng, unixMs: 0).count, 1)
        XCTAssertEqual(T.uuids(-3, v7: false, rng: &rng, unixMs: 0).count, 1)
        XCTAssertEqual(T.uuids(10_000, v7: true, rng: &rng, unixMs: 0).count, T.uuidMax)
        var a = DevRng(seed: 1)
        var b = DevRng(seed: 1)
        XCTAssertEqual(T.uuids(3, v7: false, rng: &a, unixMs: 0), T.uuids(3, v7: false, rng: &b, unixMs: 0))
        let v7 = T.uuidV7(&rng, unixMs: 0x0123_4567_89AB)
        XCTAssertTrue(v7.hasPrefix("01234567-89ab-7"))
        XCTAssertNotEqual(DevRng.random(), DevRng.random())
    }

    func testEveryToolProducesRowsOrAKeyedError() {
        var rng = DevRng(seed: 7)
        func run(_ tool: DevTool, _ s: String, _ decode: Bool) -> DevOutput {
            T.outputs(tool, s, decode: decode, now: 1_700_000_000, zone: utc, rng: &rng)
        }
        XCTAssertEqual(run(.base64, "", false), .empty)
        XCTAssertEqual(run(.base64, "hi", false), .rows([DevRow("devtools.b64.std", "aGk="), DevRow("devtools.b64.url", "aGk")]))
        XCTAssertEqual(run(.base64, "aGk=", true), .rows([DevRow("devtools.out.text", "hi")]))
        XCTAssertEqual(run(.base64, "@@@", true), .error("devtools.b64.invalid"))
        XCTAssertEqual(run(.url, "a b", false), .rows([DevRow("devtools.out.encoded", "a%20b")]))
        XCTAssertEqual(run(.jwt, "nope", false), .error("devtools.jwt.invalid"))
        guard case .rows(let counted) = run(.count, "a b\nc", false) else { return XCTFail("count") }
        XCTAssertEqual(counted[1], DevRow("devtools.count.words", "3"))
        guard case .rows(let made) = run(.uuid, "3", true) else { return XCTFail("uuid") }
        XCTAssertEqual(made[0].value.split(separator: "\n").count, 3)
        guard case .rows(let now) = run(.time, "", false) else { return XCTFail("time") }
        XCTAssertEqual(now[0].value, "1700000000")
    }

    @MainActor
    func testSwitchingToolDropsTheDecodeModeAndCopyMark() {
        let m = DevToolsModel(seed: DevRng(seed: 1), now: { Date(timeIntervalSince1970: 0) }, zone: utc)
        var copied: [String] = []
        m.copy = { copied.append($0) }
        m.tool = .base64
        m.decode = true
        m.copyRow(0, "x")
        m.tool = .url
        XCTAssertFalse(m.decode)
        XCTAssertNil(m.copied)
        XCTAssertEqual(copied, ["x"])
    }
}
