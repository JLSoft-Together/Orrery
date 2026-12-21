import XCTest
@testable import OrreryBridge

final class GitBranchOpsTests: XCTestCase {
    func testUpstreamMustBeLocalBranchRef() {
        XCTAssertTrue(ProcessGitSource.upstreamOk(remote: "origin", merge: "refs/heads/main"))
        XCTAssertFalse(ProcessGitSource.upstreamOk(remote: "origin", merge: "--upload-pack=x"))
        XCTAssertFalse(ProcessGitSource.upstreamOk(remote: "origin", merge: "-f"))
        XCTAssertFalse(ProcessGitSource.upstreamOk(remote: "origin", merge: "main"))
        XCTAssertFalse(ProcessGitSource.upstreamOk(remote: "origin", merge: "refs/heads/"))
        XCTAssertFalse(ProcessGitSource.upstreamOk(remote: "origin", merge: "refs/heads/a:refs/heads/b"))
        XCTAssertFalse(ProcessGitSource.upstreamOk(remote: "origin", merge: "refs/heads/a b"))
        XCTAssertFalse(ProcessGitSource.upstreamOk(remote: "-x", merge: "refs/heads/main"))
        XCTAssertFalse(ProcessGitSource.upstreamOk(remote: ".", merge: "refs/heads/main"))
        XCTAssertFalse(ProcessGitSource.upstreamOk(remote: "", merge: "refs/heads/main"))
    }
}
