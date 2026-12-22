import Foundation

public struct FileEntry: Sendable, Equatable, Identifiable {
    public var name: String
    public var path: String
    public var isDirectory: Bool
    public var size: Int64?
    public var id: String { path }

    public init(name: String, path: String, isDirectory: Bool, size: Int64? = nil) {
        self.name = name
        self.path = path
        self.isDirectory = isDirectory
        self.size = size
    }
}

public enum FileReadResult: Sendable, Equatable {
    case text(String)
    case binary(Int64)
    case tooLarge(Int64)
}

public enum FileError: Error, Sendable, Equatable {
    case unavailable, notFound, denied
}

public protocol FileSource: Sendable {
    func list(_ dir: String) async throws -> [FileEntry]
    func read(_ path: String, limit: Int) async throws -> FileReadResult
}

public enum FileSort {
    public static let hidden: Set<String> = [".git", ".DS_Store"]

    public static func sorted(_ entries: [FileEntry]) -> [FileEntry] {
        entries.filter { !hidden.contains($0.name) }.sorted { a, b in
            a.isDirectory != b.isDirectory ? a.isDirectory : a.name.localizedStandardCompare(b.name) == .orderedAscending
        }
    }

    public static func classify(_ data: Data, size: Int64, limit: Int) -> FileReadResult {
        if size > Int64(limit) { return .tooLarge(size) }
        if data.prefix(8192).contains(0) { return .binary(size) }
        return .text(String(decoding: data, as: UTF8.self))
    }
}

public struct LocalFileSource: FileSource {
    public init() {}

    public func list(_ dir: String) async throws -> [FileEntry] {
        try await Self.background {
            let url = URL(fileURLWithPath: dir, isDirectory: true)
            let keys: [URLResourceKey] = [.isDirectoryKey, .fileSizeKey, .isSymbolicLinkKey]
            guard let items = try? FileManager.default.contentsOfDirectory(at: url, includingPropertiesForKeys: keys, options: []) else {
                throw FileManager.default.fileExists(atPath: dir) ? FileError.denied : FileError.notFound
            }
            return FileSort.sorted(items.map { u in
                let v = try? u.resourceValues(forKeys: Set(keys))
                return FileEntry(name: u.lastPathComponent, path: (dir as NSString).appendingPathComponent(u.lastPathComponent), isDirectory: v?.isDirectory ?? false, size: v?.fileSize.map(Int64.init))
            })
        }
    }

    public func read(_ path: String, limit: Int) async throws -> FileReadResult {
        try await Self.background {
            let attrs = try? FileManager.default.attributesOfItem(atPath: path)
            guard let size = (attrs?[.size] as? NSNumber)?.int64Value else { throw FileError.notFound }
            if size > Int64(limit) { return .tooLarge(size) }
            guard let data = FileManager.default.contents(atPath: path) else { throw FileError.denied }
            return FileSort.classify(data, size: size, limit: limit)
        }
    }

    static func background<T: Sendable>(_ work: @escaping @Sendable () throws -> T) async throws -> T {
        try await withCheckedThrowingContinuation { cont in
            DispatchQueue.global(qos: .userInitiated).async { cont.resume(with: Result { try work() }) }
        }
    }
}

public struct SampleFileSource: FileSource {
    public init() {}

    public func list(_ dir: String) async throws -> [FileEntry] {
        let names: [(String, Bool)] = dir.hasSuffix("/src") || dir.hasSuffix("/rail")
            ? [("rail", true), ("fold.rs", false), ("prefs.rs", false), ("tree_cache.rs", false)]
            : [("apps", true), ("docs", true), ("src", true), (".gitignore", false), ("Cargo.toml", false), ("README.md", false)]
        return FileSort.sorted(names.map { FileEntry(name: $0.0, path: dir + "/" + $0.0, isDirectory: $0.1, size: $0.1 ? nil : 2048) })
    }

    public func read(_ path: String, limit: Int) async throws -> FileReadResult {
        let body = (1...240).map { i in
            i % 12 == 0 ? "    pub fn toggle(&mut self, id: &str) -> bool { self.fold_key(id) }" : "    let line_\(i) = fold_state.rows[\(i)].clone();"
        }
        return .text((["use std::collections::HashSet;", "", "pub struct FoldState {"] + body + ["}"]).joined(separator: "\n"))
    }
}

public enum FileSourceFactory {
    public static func make(environment: [String: String] = ProcessInfo.processInfo.environment) -> any FileSource {
        environment["ORRERY_SOURCE"] == "fixture" ? SampleFileSource() : LocalFileSource()
    }
}
