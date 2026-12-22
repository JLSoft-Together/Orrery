import Foundation
import OrreryBridge

public struct DiskVolume: Sendable, Equatable, Identifiable {
    public var mount: String
    public var label: String
    public var fs: String
    public var kind: String
    public var network: Bool
    public var total: Double
    public var free: Double
    public var id: String { mount }

    public var usedPct: Double {
        guard total > 0 else { return 0 }
        return min(max((total - free) / total * 100, 0), 100)
    }

    public var title: String { label.isEmpty || label == mount ? mount : "\(label) (\(mount))" }

    public var isSystem: Bool {
        mount == "/Volumes/Recovery" || mount.contains("/Library/Developer/")
            || ["/System/", "/private/", "/dev"].contains { mount.hasPrefix($0) }
    }
}

public struct DiskEntry: Sendable, Equatable, Identifiable {
    public var path: String
    public var name: String
    public var size: Double
    public var dir: Bool
    public var mtime: Double
    public var cloud: Bool
    public var kind: String?
    public var id: String { path }
    public var group: DiskGroup { DiskGroup.of(dir: dir, name: name, kind: kind) }
}

public struct DiskChildren: Sendable, Equatable {
    public var path: String = ""
    public var size: Double = 0
    public var total: Double = 0
    public var items: [DiskEntry] = []
}

public struct DiskSearchResult: Sendable, Equatable {
    public var total: Double = 0
    public var ms: Double = 0
    public var items: [DiskEntry] = []
}

public struct DiskStatus: Sendable, Equatable {
    public var scanning = false
    public var paused = false
    public var indexed = false
    public var roots: [String] = []
    public var scannedAt: Double?
    public var entries: Double?
}

public struct DiskProgress: Sendable, Equatable {
    public var files: Double = 0
    public var bytes: Double = 0
    public var current = ""
    public var elapsedMs: Double = 0
}

public struct DiskDone: Sendable, Equatable {
    public var ok = false
    public var cancelled = false
    public var error: String?
    public var entries: Double?
    public var bytes: Double?
}

public struct DeletedItem: Sendable, Equatable {
    public var path: String
    public var size: Double
}

public struct FailedItem: Sendable, Equatable {
    public var path: String
    public var reason: String
}

public struct DiskDeleteResult: Sendable, Equatable {
    public var done: [DeletedItem] = []
    public var failed: [FailedItem] = []
    public var freed: Double = 0
    public var permanent = false
    public var cancelled = false
}

public struct ScanStarted: Sendable, Equatable {
    public var started = false
    public var error: String?
}

public enum DiskDTO {
    private static func num(_ v: JSONValue?) -> Double { v?.number ?? 0 }
    private static func str(_ v: JSONValue?) -> String { v?.string ?? "" }

    public static func entry(_ v: JSONValue) -> DiskEntry? {
        guard v.object != nil else { return nil }
        return DiskEntry(
            path: str(v["path"]), name: str(v["name"]), size: num(v["size"]), dir: v["dir"]?.bool ?? false,
            mtime: num(v["mtime"]), cloud: v["cloud"]?.bool ?? false, kind: v["kind"]?.string
        )
    }

    private static func entries(_ v: JSONValue?) -> [DiskEntry] {
        (v?.array ?? []).compactMap(entry)
    }

    public static func volumes(_ v: JSONValue) -> [DiskVolume] {
        (v.array ?? []).compactMap { x in
            guard let mount = x["mount"]?.string else { return nil }
            return DiskVolume(
                mount: mount, label: str(x["label"]), fs: str(x["fs"]), kind: str(x["kind"]),
                network: x["network"]?.bool ?? false, total: num(x["total"]), free: num(x["free"])
            )
        }
    }

    public static func children(_ v: JSONValue) -> DiskChildren? {
        guard v.object != nil else { return nil }
        return DiskChildren(path: str(v["path"]), size: num(v["size"]), total: num(v["total"]), items: entries(v["items"]))
    }

    public static func search(_ v: JSONValue) -> DiskSearchResult {
        DiskSearchResult(total: num(v["total"]), ms: num(v["ms"]), items: entries(v["items"]))
    }

    public static func status(_ v: JSONValue) -> DiskStatus {
        DiskStatus(
            scanning: v["scanning"]?.bool ?? false, paused: v["paused"]?.bool ?? false, indexed: v["indexed"]?.bool ?? false,
            roots: (v["roots"]?.array ?? []).compactMap(\.string), scannedAt: v["scannedAt"]?.number, entries: v["entries"]?.number
        )
    }

    public static func progress(_ v: JSONValue) -> DiskProgress {
        DiskProgress(files: num(v["files"]), bytes: num(v["bytes"]), current: str(v["current"]), elapsedMs: num(v["elapsedMs"]))
    }

    public static func done(_ v: JSONValue) -> DiskDone {
        DiskDone(
            ok: v["ok"]?.bool ?? false, cancelled: v["cancelled"]?.bool ?? false, error: v["error"]?.string,
            entries: v["entries"]?.number, bytes: v["bytes"]?.number
        )
    }

    public static func delete(_ v: JSONValue) -> DiskDeleteResult {
        DiskDeleteResult(
            done: (v["done"]?.array ?? []).map { DeletedItem(path: str($0["path"]), size: num($0["size"])) },
            failed: (v["failed"]?.array ?? []).map { FailedItem(path: str($0["path"]), reason: str($0["reason"])) },
            freed: num(v["freed"]), permanent: v["permanent"]?.bool ?? false, cancelled: v["cancelled"]?.bool ?? false
        )
    }

    public static func scanStarted(_ v: JSONValue) -> ScanStarted {
        ScanStarted(started: v["started"]?.bool ?? false, error: v["error"]?.string)
    }

    public static func scanArgs(roots: [String], level: String = "balanced", excludes: [String] = []) -> [JSONValue] {
        [.object(["roots": .array(roots.map { .string($0) }), "level": .string(level), "excludes": .array(excludes.map { .string($0) })])]
    }

    public static func childrenArgs(path: String, sort: String = "size", limit: Int = 500) -> [JSONValue] {
        [.object(["path": .string(path), "sort": .string(sort), "limit": .number(Double(limit))])]
    }

    public static func deleteArgs(paths: [String], permanent: Bool) -> [JSONValue] {
        [.object(["paths": .array(paths.map { .string($0) }), "permanent": .bool(permanent)])]
    }

    public static func searchArgs(query: String, limit: Int = 200) -> [JSONValue] {
        [.object(["query": .string(query), "limit": .number(Double(limit))])]
    }
}
