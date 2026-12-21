import XCTest
import OrreryBridge
@testable import FeatureRun

@MainActor
final class DeviceMenuBrowserTests: XCTestCase {
    func testOnlyHttpHttpsAndLocalhostAreAccepted() {
        XCTAssertEqual(BrowserLink.url("https://example.com/a?b=1")?.absoluteString, "https://example.com/a?b=1")
        XCTAssertEqual(BrowserLink.url("http://localhost:3000")?.absoluteString, "http://localhost:3000")
        XCTAssertEqual(BrowserLink.url("localhost:5173/app")?.absoluteString, "http://localhost:5173/app")
        XCTAssertEqual(BrowserLink.url("  127.0.0.1:8080  ")?.absoluteString, "http://127.0.0.1:8080")
        for bad in ["", "   ", "file:///etc/passwd", "javascript:alert(1)", "data:text/html,x", "ftp://host/x", "mailto:a@b.c", "orrery://open", "tel:abc", "tel:123", "mailto:x@y.z", "http://", "http://user:pw@host", "localhost:99999", "http://a b", "x" + String(repeating: "a", count: 2100)] {
            XCTAssertNil(BrowserLink.url(bad), bad)
        }
    }

    func testMenuOpensValidUrlThroughOpener() {
        var opened: [URL] = []
        let m = DeviceMenuModel(opener: { opened.append($0); return true })
        m.url = "http://localhost:3000"
        XCTAssertEqual(m.openInBrowser(), .opened(URL(string: "http://localhost:3000")!))
        XCTAssertEqual(opened.map(\.absoluteString), ["http://localhost:3000"])
        XCTAssertEqual(m.openNote, .opened(URL(string: "http://localhost:3000")!))
    }

    func testMenuBlocksUnknownSchemeAndReportsOpenerFailure() {
        var calls = 0
        let m = DeviceMenuModel(opener: { _ in calls += 1; return false })
        m.url = "file:///Applications"
        XCTAssertEqual(m.openInBrowser(), .invalid)
        m.url = "javascript:alert(1)"
        XCTAssertEqual(m.openInBrowser(), .invalid)
        XCTAssertEqual(calls, 0)
        m.url = "https://example.com"
        XCTAssertEqual(m.openInBrowser(), .failed)
        XCTAssertEqual(calls, 1)
        XCTAssertEqual(m.openNote, .failed)
    }
}

final class AppDataSingleConfirmTests: XCTestCase {
    private func source(_ name: String) throws -> String {
        let dir = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
        return try String(contentsOf: dir.appendingPathComponent("Sources/FeatureRun/\(name)"), encoding: .utf8)
    }

    func testWritePathsHaveNoConfirmCardInApp() throws {
        for f in ["DeviceAppDataView.swift", "DeviceAppPrefsView.swift", "DeviceAppDataModel+Backup.swift", "DeviceAppDataModel+Prefs.swift", "DeviceAppDataModel.swift"] {
            XCTAssertFalse(try source(f).contains("ConfirmCard"), f)
        }
    }

    func testEveryWritePathStillReachesCoreWhichConfirmsOnce() async throws {
        let mutating = ["ccm:appdata-prefs-write", "ccm:appdata-prefs-restore", "ccm:appdata-import", "ccm:dev-clear-data"]
        let model = try source("DeviceAppDataModel+Prefs.swift") + source("DeviceAppDataModel+Backup.swift")
        for ch in mutating { XCTAssertTrue(model.contains(ch), ch) }
    }
}

@MainActor
final class FilesDeleteSingleConfirmTests: XCTestCase {
    func testDeleteGoesStraightToCore() async throws {
        let src = try String(contentsOf: URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent().appendingPathComponent("Sources/FeatureRun/DeviceFilesView.swift"), encoding: .utf8)
        XCTAssertFalse(src.contains("devtools.files.delete.title"))
        XCTAssertTrue(src.contains("model.delete(e)"))
    }
}
