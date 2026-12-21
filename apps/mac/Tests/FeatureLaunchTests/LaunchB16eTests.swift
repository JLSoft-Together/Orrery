import XCTest
import OrreryBridge
@testable import FeatureLaunch

@MainActor
final class LaunchB16eTests: XCTestCase {
    func defaults() -> UserDefaults { UserDefaults(suiteName: "b16e-\(UUID().uuidString)")! }

    func machines() -> [LaunchMachine] {
        let local = MachineInfo(id: MachineInfo.localId, name: "Local Mac", link: .local, reach: .online)
        let projects = ["/w/a", "/w/b", "/w/c"].map { LaunchProject(path: $0, name: String($0.dropFirst(3))) }
        return [LaunchMachine(info: local, sessionCount: 1, projects: projects)]
    }

    func testNormalizeAcceptsOnlyHttpAndHttps() {
        XCTAssertEqual(LaunchWebURL.normalize("localhost:3000")?.absoluteString, "http://localhost:3000")
        XCTAssertEqual(LaunchWebURL.normalize(" https://example.com/a ")?.absoluteString, "https://example.com/a")
        XCTAssertNil(LaunchWebURL.normalize("file:///etc/passwd"))
        XCTAssertNil(LaunchWebURL.normalize("javascript://x"))
        XCTAssertNil(LaunchWebURL.normalize("ftp://host"))
        XCTAssertNil(LaunchWebURL.normalize(""))
        XCTAssertNil(LaunchWebURL.normalize("http://"))
        XCTAssertNil(LaunchWebURL.normalize("two words"))
        XCTAssertFalse(LaunchWebURL.isOpenable(URL(string: "mailto:a@b.c")!))
        XCTAssertEqual(LaunchWebURL.display(URL(string: "http://localhost:3000/")!), "localhost:3000")
    }

    func testPinOrderAndLimit() {
        var pins: [String] = []
        pins = LaunchRecent.togglePin(pins, path: "/a")
        pins = LaunchRecent.togglePin(pins, path: "/b")
        XCTAssertEqual(pins, ["/a", "/b"])
        pins = LaunchRecent.togglePin(pins, path: "/a")
        XCTAssertEqual(pins, ["/b"])
        for i in 0..<12 { pins = LaunchRecent.togglePin(pins, path: "/p\(i)") }
        XCTAssertEqual(pins.count, LaunchRecent.max)
        XCTAssertEqual(
            LaunchRecent.ordered(pinned: ["/b"], recent: ["/a", "/b", "/c"], known: ["/a", "/b", "/c"]),
            ["/b", "/a", "/c"]
        )
        XCTAssertEqual(LaunchRecent.ordered(pinned: ["/gone"], recent: ["/a"], known: ["/a"]), ["/a"])
    }

    func testModelPinMovesToTopAndPersists() {
        let d = defaults()
        LaunchRecent.record("/w/a", defaults: d)
        LaunchRecent.record("/w/b", defaults: d)
        LaunchRecent.record("/w/c", defaults: d)
        let m = NewSessionModel(machines: machines(), defaults: d)
        XCTAssertEqual(m.recent.map(\.path), ["/w/c", "/w/b", "/w/a"])
        m.togglePin("/w/a")
        XCTAssertEqual(m.recent.map(\.path), ["/w/a", "/w/c", "/w/b"])
        XCTAssertTrue(m.isPinned("/w/a"))
        let again = NewSessionModel(machines: machines(), defaults: d)
        XCTAssertEqual(again.recent.map(\.path), ["/w/a", "/w/c", "/w/b"])
        again.togglePin("/w/a")
        XCTAssertEqual(again.recent.map(\.path), ["/w/c", "/w/b", "/w/a"])
        XCTAssertNil(NewSessionModel(machines: machines(), defaults: defaults()).recent.first)
    }

    func testBrowserRowTogglesFieldAndSubmitOpensValidUrlOnly() {
        let d = defaults()
        let m = NewSessionModel(machines: machines(), preferredProject: "/w/a", defaults: d)
        XCTAssertNil(m.quickRows.first { $0.kind == .devUrl }?.reason.flatMap { $0 == "launch.q.devUrlNone" ? nil : $0 })
        XCTAssertNil(m.quickAction(.devUrl))
        XCTAssertTrue(m.quickRows.first { $0.kind == .browser }!.enabled)
        XCTAssertNil(m.quickAction(.browser))
        XCTAssertTrue(m.urlField)
        m.urlDraft = "file:///x"
        XCTAssertNil(m.submitUrl())
        XCTAssertTrue(m.urlInvalid)
        XCTAssertNil(d.string(forKey: LaunchWebURL.devKey))
        m.urlDraft = "http://localhost:5173"
        let url = URL(string: "http://localhost:5173")!
        XCTAssertEqual(m.submitUrl(), .open(url))
        XCTAssertFalse(m.urlField)
        XCTAssertFalse(m.urlInvalid)
        XCTAssertEqual(d.string(forKey: LaunchWebURL.devKey), "http://localhost:5173")
        XCTAssertEqual(m.quickAction(.devUrl), .open(url))
        XCTAssertNil(m.quickRows.first { $0.kind == .devUrl }?.reason)
        XCTAssertEqual(NewSessionModel(machines: machines(), defaults: d).quickAction(.devUrl), .open(url))
    }

    func testStoredNonWebDevUrlIsIgnored() {
        let d = defaults()
        d.set("file:///etc/hosts", forKey: LaunchWebURL.devKey)
        let m = NewSessionModel(machines: machines(), preferredProject: "/w/a", defaults: d)
        XCTAssertNil(m.devUrlValue)
        XCTAssertNil(m.quickAction(.devUrl))
        XCTAssertEqual(m.quickRows.first { $0.kind == .devUrl }?.reason, "launch.q.devUrlNone")
    }
}
