import XCTest
@testable import FeatureWorkspace

final class ChatSendTests: XCTestCase {
    func testRefusalsMapToResults() {
        XCTAssertEqual(ChatSendResult.of(refusal: nil), .sent)
        XCTAssertEqual(ChatSendResult.of(refusal: "draft"), .draft)
        XCTAssertEqual(ChatSendResult.of(refusal: "too-long"), .tooLong)
        XCTAssertEqual(ChatSendResult.of(refusal: "offline"), .gone)
        XCTAssertEqual(ChatSendResult.of(refusal: "other"), .failed)
    }

    func testOnlyTypedTextClearsTheDraft() {
        XCTAssertEqual(ChatSendResult.allCases.filter(\.clearsDraft), [.sent, .textOnly])
        XCTAssertNil(ChatSendResult.sent.noteKey)
        XCTAssertFalse(ChatBlock.busy.locksField)
        XCTAssertTrue(ChatBlock.ended.locksField)
    }
}
