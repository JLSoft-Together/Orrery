import XCTest
@testable import FeatureGit

final class DiffNotesHunkTests: XCTestCase {
    func testMarkFileLevelHandlesHunkAfterPath() {
        let text = "1. a.swift:0 @@ -1 +1 @@\n   t\n2. b.swift:0\n   u\n3. c.swift:0 (removed line)\n4. d.swift:10\n   code:0 x"
        let out = DiffNotesPrompt.markFileLevel(text, label: "(file)")
        XCTAssertTrue(out.contains("1. a.swift (file) @@ -1 +1 @@"))
        XCTAssertTrue(out.contains("2. b.swift (file)\n"))
        XCTAssertTrue(out.contains("3. c.swift (file) (removed line)"))
        XCTAssertTrue(out.contains("4. d.swift:10\n   code:0 x"))
    }
}
