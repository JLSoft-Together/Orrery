import XCTest
@testable import OrreryBridge

final class WebURLTests: XCTestCase {
    func testAccepted() {
        let cases: [(String, String)] = [
            ("localhost:3000", "http://localhost:3000"),
            ("example.com", "https://example.com"),
            ("  example.com/a?b=1 ", "https://example.com/a?b=1"),
            ("http://localhost:3000", "http://localhost:3000"),
            ("HTTPS://Example.com", "https://example.com"),
            ("http://example.com:65535", "http://example.com:65535"),
            ("https://xn--bcher-kva.example/", "https://xn--bcher-kva.example/"),
        ]
        for (input, want) in cases { XCTAssertEqual(WebURL.normalize(input)?.absoluteString.lowercased(), want.lowercased(), input) }
    }

    func testRejected() {
        let bad = [
            "", "   ", "tel:123", "mailto:x@y.z", "http://user:pw@h", "http://user@h.com", "user:pw@example.com",
            "example.com:99999", "http://h:99999", "http://h:0", "javascript:alert(1)", "javascript://x", "file:///etc/passwd",
            "ftp://host", "http://", "two words", "http://a b", "localhost:", ":3000", "intranet", "x@y.z", ".com", "a.",
            "data:text/html,x", "orrery://open", String(repeating: "a", count: 2100) + ".com",
        ]
        for input in bad { XCTAssertNil(WebURL.normalize(input), input) }
    }

    func testIdn() {
        let u = WebURL.normalize("bücher.example")
        XCTAssertEqual(u?.scheme, "https")
        XCTAssertFalse((u?.host ?? "").isEmpty)
    }
}
