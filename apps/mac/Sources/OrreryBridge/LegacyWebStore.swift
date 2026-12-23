import Foundation
import SQLite3

public struct LegacyWebStore: Sendable {
    public enum Found: Equatable, Sendable {
        case nothing
        case unreadable
        case values([String: String])
    }

    public static let bundle = "dev.ccm.monitor"
    static let database = "localstorage.sqlite3"
    static let host = "127.0.0.1"
    static let maxBytes = 64 * 1024 * 1024
    static let maxRows = 5000

    struct Origin: Equatable {
        var scheme: String
        var host: String
        var port: UInt16?
    }

    let root: URL
    let scratch: URL

    public init(root: URL, scratch: URL = FileManager.default.temporaryDirectory) {
        self.root = root
        self.scratch = scratch
    }

    public static func standard(home: URL = FileManager.default.homeDirectoryForCurrentUser) -> LegacyWebStore {
        LegacyWebStore(root: home.appendingPathComponent("Library/WebKit/\(bundle)/WebsiteData/Default", isDirectory: true))
    }

    public func read(port: UInt16) -> Found {
        var broken = false
        var best: [String: String] = [:]
        for (origin, file) in databases() {
            guard let values = Self.copyAndRead(file, scratch: scratch) else {
                broken = true
                continue
            }
            guard !values.isEmpty else { continue }
            if origin.port == port { return .values(values) }
            if values.count > best.count { best = values }
        }
        if broken { return .unreadable }
        return best.isEmpty ? .nothing : .values(best)
    }

    private func databases() -> [(Origin, URL)] {
        var out: [(Origin, URL)] = []
        for top in Self.folders(root) {
            for inner in Self.folders(top) {
                let file = inner.appendingPathComponent("LocalStorage/\(Self.database)")
                guard FileManager.default.fileExists(atPath: file.path),
                      let data = try? Data(contentsOf: inner.appendingPathComponent("origin")),
                      let origin = Self.origin(data), origin.scheme == "http", origin.host == Self.host else { continue }
                out.append((origin, file))
            }
        }
        return out.sorted { $0.1.path < $1.1.path }
    }

    private static func folders(_ dir: URL) -> [URL] {
        let list = (try? FileManager.default.contentsOfDirectory(at: dir, includingPropertiesForKeys: [.isDirectoryKey])) ?? []
        return list.filter { (try? $0.resourceValues(forKeys: [.isDirectoryKey]).isDirectory) == true }
    }

    static func origin(_ data: Data) -> Origin? {
        var bytes = Array(data.prefix(4096))[...]
        guard one(&bytes) != nil else { return nil }
        return one(&bytes)
    }

    private static func one(_ bytes: inout ArraySlice<UInt8>) -> Origin? {
        guard let scheme = text(&bytes), let host = text(&bytes), let has = bytes.popFirst(), has <= 1 else { return nil }
        guard has == 1 else { return Origin(scheme: scheme, host: host, port: nil) }
        guard let low = bytes.popFirst(), let high = bytes.popFirst() else { return nil }
        return Origin(scheme: scheme, host: host, port: UInt16(low) | UInt16(high) << 8)
    }

    private static func text(_ bytes: inout ArraySlice<UInt8>) -> String? {
        guard bytes.count >= 5 else { return nil }
        var count = 0
        for shift in 0..<4 { count |= Int(bytes.removeFirst()) << (8 * shift) }
        let latin = bytes.removeFirst()
        let size = latin == 1 ? count : count * 2
        guard latin <= 1, size <= bytes.count else { return nil }
        let raw = Data(bytes.prefix(size))
        bytes = bytes.dropFirst(size)
        return String(data: raw, encoding: latin == 1 ? .isoLatin1 : .utf16LittleEndian)
    }

    static func copyAndRead(_ file: URL, scratch: URL) -> [String: String]? {
        let fm = FileManager.default
        let dir = scratch.appendingPathComponent("orrery-legacy-\(UUID().uuidString)", isDirectory: true)
        guard (try? fm.createDirectory(at: dir, withIntermediateDirectories: true, attributes: [.posixPermissions: 0o700])) != nil else { return nil }
        defer { try? fm.removeItem(at: dir) }
        let copy = dir.appendingPathComponent(database)
        for suffix in ["", "-wal", "-shm"] {
            let from = file.path + suffix
            guard fm.fileExists(atPath: from) else { continue }
            let size = (try? fm.attributesOfItem(atPath: from)[.size] as? Int) ?? 0
            guard size <= maxBytes, (try? fm.copyItem(atPath: from, toPath: copy.path + suffix)) != nil else { return nil }
        }
        return query(copy)
    }

    private static func query(_ file: URL) -> [String: String]? {
        var db: OpaquePointer?
        defer { sqlite3_close(db) }
        guard sqlite3_open_v2(file.path, &db, SQLITE_OPEN_READWRITE, nil) == SQLITE_OK else { return nil }
        var statement: OpaquePointer?
        defer { sqlite3_finalize(statement) }
        guard sqlite3_prepare_v2(db, "SELECT key, value FROM ItemTable WHERE key GLOB 'ccm.*' LIMIT \(maxRows)", -1, &statement, nil) == SQLITE_OK else { return nil }
        var out: [String: String] = [:]
        while true {
            switch sqlite3_step(statement) {
            case SQLITE_ROW:
                guard let key = sqlite3_column_text(statement, 0), let value = value(statement) else { continue }
                out[String(cString: key)] = value
            case SQLITE_DONE:
                return out
            default:
                return nil
            }
        }
    }

    private static func value(_ statement: OpaquePointer?) -> String? {
        if sqlite3_column_type(statement, 1) == SQLITE_TEXT { return sqlite3_column_text(statement, 1).map { String(cString: $0) } }
        guard let raw = sqlite3_column_blob(statement, 1) else { return "" }
        let count = Int(sqlite3_column_bytes(statement, 1))
        guard count % 2 == 0 else { return nil }
        return String(data: Data(bytes: raw, count: count), encoding: .utf16LittleEndian)
    }
}
