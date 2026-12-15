import XCTest
@testable import FeatureAgentTools

final class SecretTests: XCTestCase {
    let gh = "ghp_A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5p6"
    let aws = "AKIAQ3EGRTWYZ7KJ2M4N"

    func kinds(_ path: String, _ text: String) -> [SecretKind] {
        SecretScan.scan([(path, text)]).map(\.kind)
    }

    func testDetectsKnownKinds() {
        XCTAssertEqual(kinds("src/api.ts", "const t = '\(gh)'"), [.github])
        XCTAssertEqual(kinds("deploy.sh", "export AWS_ACCESS_KEY_ID=\(aws)"), [.aws])
        XCTAssertEqual(kinds("a.txt", "key sk-proj-abcDEF123456"), [.openai])
        XCTAssertEqual(kinds("a.txt", "xoxb-1234567890-abcdef"), [.slack])
        XCTAssertEqual(kinds("a.txt", "CF=cfut_AbCdEf1234567890xyz"), [.cloudflare])
        XCTAssertEqual(kinds("keys/id_rsa", "-----BEGIN RSA PRIVATE KEY-----"), [.privateKey])
    }

    func testEnvAndAssignment() {
        XCTAssertTrue(kinds(".env", "STRIPE_SECRET=Zq81kLmn02pX").contains(.env))
        XCTAssertTrue(kinds("config/app.yml", "api_key: Zq81kLmn02pXabCd9").contains(.assignment))
        XCTAssertTrue(kinds("src/a.ts", "const password = \"Zq81kLmn02pXabCd9\"").contains(.assignment))
    }

    func testNoFalsePositives() {
        XCTAssertTrue(kinds("README.md", "Run the build and open the token page.").isEmpty)
        XCTAssertTrue(kinds("src/a.ts", "const token = process.env.TOKEN").isEmpty)
        XCTAssertTrue(kinds("src/a.ts", "const t = 'sk-xxxxxxxxxx'").isEmpty)
        XCTAssertTrue(kinds("src/a.ts", "let password = \"\"").isEmpty)
        XCTAssertTrue(kinds("config.yml", "password: ${DB_PASSWORD}").isEmpty)
        XCTAssertTrue(kinds("a.ts", "const session = 3").isEmpty)
        XCTAssertTrue(kinds("src/a.ts", "let x = \"hello world value\"").isEmpty)
        XCTAssertTrue(kinds("a.ts", "AKIA short").isEmpty)
    }

    func testTemplatesSkipped() {
        XCTAssertTrue(kinds(".env.example", "STRIPE_SECRET=Zq81kLmn02pX").isEmpty)
        XCTAssertTrue(kinds("keys.template", "-----BEGIN PRIVATE KEY-----").isEmpty)
    }

    func testLineNumbersAndMask() {
        let hits = SecretScan.scan([("a.txt", "one\r\ntwo \(gh)\r\n")])
        XCTAssertEqual(hits.count, 1)
        XCTAssertEqual(hits[0].line, 2)
        XCTAssertEqual(hits[0].masked, "ghp_****")
    }

    func testGroupingAndUnstage() {
        let a = SecretHit(path: "a", line: 5, kind: .aws, masked: "AKIA****")
        let b = SecretHit(path: "a", line: 2, kind: .github, masked: "ghp_****")
        let c = SecretHit(path: "b", line: 1, kind: .env, masked: ".env****")
        let g = SecretScan.group([a, b, c])
        XCTAssertEqual(g.map(\.path), ["a", "b"])
        XCTAssertEqual(g[0].kinds.map(\.kind), [.github, .aws])
        XCTAssertEqual(g[0].count, 2)
        XCTAssertEqual(SecretScan.without([a, b, c], path: "a"), [c])
    }

    func testNoticeThreshold() {
        XCTAssertEqual(SecretScan.noticeAfter, 0.3)
        XCTAssertFalse(SecretScan.shouldNotice(elapsed: 0.3))
        XCTAssertTrue(SecretScan.shouldNotice(elapsed: 0.31))
    }
}
