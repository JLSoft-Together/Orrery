import SQLite3
import XCTest
@testable import OrreryBridge

final class LegacyWebStoreTests: XCTestCase {
    private var root = URL(fileURLWithPath: "/")
    private var scratch: URL { root.appendingPathComponent("scratch") }
    private var web: URL { root.appendingPathComponent("Default") }

    override func setUpWithError() throws {
        root = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-webkit-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
    }

    override func tearDown() {
        try? FileManager.default.removeItem(at: root)
    }

    private func origin(_ host: String, _ port: UInt16?) -> Data {
        var one = Data()
        for text in ["http", host] {
            one.append(contentsOf: withUnsafeBytes(of: UInt32(text.utf8.count).littleEndian, Array.init))
            one.append(1)
            one.append(contentsOf: Array(text.utf8))
        }
        one.append(port == nil ? 0 : 1)
        if let port { one.append(contentsOf: withUnsafeBytes(of: port.littleEndian, Array.init)) }
        return one + one
    }

    @discardableResult
    private func store(_ name: String, host: String = "127.0.0.1", port: UInt16?, _ rows: [String: String], keepOpen: Bool = false) throws -> (URL, OpaquePointer?) {
        let dir = web.appendingPathComponent("\(name)/\(name)")
        try FileManager.default.createDirectory(at: dir.appendingPathComponent("LocalStorage"), withIntermediateDirectories: true)
        try origin(host, port).write(to: dir.appendingPathComponent("origin"))
        let file = dir.appendingPathComponent("LocalStorage/localstorage.sqlite3")
        var db: OpaquePointer?
        XCTAssertEqual(sqlite3_open(file.path, &db), SQLITE_OK)
        sqlite3_exec(db, "PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0; CREATE TABLE ItemTable (key TEXT UNIQUE ON CONFLICT REPLACE, value BLOB NOT NULL ON CONFLICT FAIL)", nil, nil, nil)
        for (key, value) in rows {
            let hex = (value.data(using: .utf16LittleEndian) ?? Data()).map { String(format: "%02x", $0) }.joined()
            XCTAssertEqual(sqlite3_exec(db, "INSERT INTO ItemTable VALUES ('\(key)', x'\(hex)')", nil, nil, nil), SQLITE_OK)
        }
        if keepOpen { return (file, db) }
        sqlite3_close(db)
        return (file, nil)
    }

    private func read(_ port: UInt16 = 4317) -> LegacyWebStore.Found {
        LegacyWebStore(root: web, scratch: scratch).read(port: port)
    }

    private func scratchIsEmpty() -> Bool {
        (try? FileManager.default.contentsOfDirectory(atPath: scratch.path))?.isEmpty == true
    }

    func testOriginFileOfTheOldAppIsFiftyTwoBytesAndDecodes() {
        XCTAssertEqual(origin("127.0.0.1", 4317).count, 52)
        XCTAssertEqual(LegacyWebStore.origin(origin("127.0.0.1", 4317)), .init(scheme: "http", host: "127.0.0.1", port: 4317))
        XCTAssertEqual(LegacyWebStore.origin(origin("a.b", nil)), .init(scheme: "http", host: "a.b", port: nil))
        XCTAssertNil(LegacyWebStore.origin(Data()))
        XCTAssertNil(LegacyWebStore.origin(Data(repeating: 0xff, count: 52)))
        XCTAssertNil(LegacyWebStore.origin(origin("127.0.0.1", 4317).prefix(40)))
    }

    func testOnlyCcmKeysOfTheRightOriginAreRead() throws {
        try store("a", port: 4317, ["ccm.locale": "vi", "ccm.note": "Tiếng Việt", "ccm.empty": "", "token": "secret"])
        try store("b", port: 5173, ["ccm.a": "1", "ccm.b": "1", "ccm.c": "1", "ccm.d": "1"])
        try store("c", host: "example.com", port: nil, ["ccm.locale": "en"])
        XCTAssertEqual(read(), .values(["ccm.locale": "vi", "ccm.note": "Tiếng Việt", "ccm.empty": ""]))
        XCTAssertTrue(scratchIsEmpty())
    }

    func testAnotherLoopbackPortIsTheFallback() throws {
        try store("a", port: 5123, ["ccm.locale": "vi"])
        try store("c", host: "example.com", port: 4317, ["ccm.locale": "en", "ccm.x": "1"])
        XCTAssertEqual(read(), .values(["ccm.locale": "vi"]))
    }

    func testRowsStillInTheWalAreReadAndTheSourceIsUntouched() throws {
        let (file, db) = try store("a", port: 4317, ["ccm.locale": "vi"], keepOpen: true)
        defer { sqlite3_close(db) }
        let wal = URL(fileURLWithPath: file.path + "-wal")
        let before = (try Data(contentsOf: file), try Data(contentsOf: wal))
        XCTAssertFalse(before.1.isEmpty)
        XCTAssertEqual(read(), .values(["ccm.locale": "vi"]))
        XCTAssertEqual(try Data(contentsOf: file), before.0)
        XCTAssertEqual(try Data(contentsOf: wal), before.1)
        XCTAssertTrue(scratchIsEmpty())
    }

    func testMissingEmptyAndBrokenStores() throws {
        XCTAssertEqual(read(), .nothing)
        let (file, _) = try store("a", port: 4317, ["token": "x"])
        XCTAssertEqual(read(), .nothing)
        for suffix in ["-wal", "-shm"] { try? FileManager.default.removeItem(atPath: file.path + suffix) }
        try Data(repeating: 7, count: 8192).write(to: file)
        XCTAssertEqual(read(), .unreadable)
        XCTAssertTrue(scratchIsEmpty())
    }

    func testAFullOrMissingScratchDiskIsUnreadableNotACrash() throws {
        try store("a", port: 4317, ["ccm.locale": "vi"])
        let blocked = root.appendingPathComponent("file")
        try Data().write(to: blocked)
        XCTAssertEqual(LegacyWebStore(root: web, scratch: blocked).read(port: 4317), .unreadable)
    }
}
