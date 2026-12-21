import XCTest
import OrreryBridge
@testable import FeatureRun

@MainActor
final class DeviceDropConfirmTests: XCTestCase {
    private func model() async -> (DeviceFilesModel, FakeChannels) {
        let list: JSONValue = .object(["ok": .bool(true), "path": .string("/sdcard"), "entries": .array([
            .object(["name": .string("a.txt"), "kind": .string("file"), "size": .number(10), "modified": .null]),
            .object(["name": .string("d"), "kind": .string("dir"), "size": .null, "modified": .null]),
        ]), "skipped": .number(0)])
        let push: JSONValue = .object(["ok": .bool(true), "pushed": .array([.string("f")]), "skipped": .array([])])
        let fake = FakeChannels(["ccm:devfs-list": list, "ccm:devfs-push": push])
        let m = DeviceFilesModel(id: "abc", hub: ChannelHub(channels: fake), defaults: UserDefaults(suiteName: "drop-\(UUID().uuidString)")!)
        await m.load()
        return (m, fake)
    }

    private func tmp(_ names: [String]) throws -> (String, [String]) {
        let dir = NSTemporaryDirectory() + "drop-\(UUID().uuidString)"
        try FileManager.default.createDirectory(atPath: dir, withIntermediateDirectories: true)
        for n in names where !n.hasSuffix("/") { FileManager.default.createFile(atPath: dir + "/" + n, contents: Data("x".utf8)) }
        for n in names where n.hasSuffix("/") { try FileManager.default.createDirectory(atPath: dir + "/" + n, withIntermediateDirectories: true) }
        return (dir, names.map { dir + "/" + $0.replacingOccurrences(of: "/", with: "") })
    }

    func testNewFileKeepsAppConfirm() async throws {
        let (m, fake) = await model()
        let (dir, paths) = try tmp(["new.txt"])
        defer { try? FileManager.default.removeItem(atPath: dir) }
        await m.submitDrop(paths)
        XCTAssertEqual(m.pendingDrop, paths)
        XCTAssertEqual(fake.called("ccm:devfs-push"), 0)
    }

    func testOverwriteSkipsAppConfirmAndLetsCoreAsk() async throws {
        let (m, fake) = await model()
        let (dir, paths) = try tmp(["a.txt"])
        defer { try? FileManager.default.removeItem(atPath: dir) }
        await m.submitDrop(paths)
        XCTAssertNil(m.pendingDrop)
        XCTAssertEqual(fake.called("ccm:devfs-push"), 1)
    }

    func testMixedNewAndOverwriteSkipsAppConfirm() async throws {
        let (m, fake) = await model()
        let (dir, paths) = try tmp(["a.txt", "b.txt"])
        defer { try? FileManager.default.removeItem(atPath: dir) }
        await m.submitDrop(paths)
        XCTAssertNil(m.pendingDrop)
        XCTAssertEqual(fake.called("ccm:devfs-push"), 1)
    }

    func testLocalFolderNamedLikeRemoteFileKeepsAppConfirm() async throws {
        let (m, fake) = await model()
        let (dir, paths) = try tmp(["a.txt/"])
        defer { try? FileManager.default.removeItem(atPath: dir) }
        await m.submitDrop(paths)
        XCTAssertEqual(m.pendingDrop, paths)
        XCTAssertEqual(fake.called("ccm:devfs-push"), 0)
    }
}
