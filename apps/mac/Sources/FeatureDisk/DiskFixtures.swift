import Foundation
import OrreryBridge

public enum DiskFixtures {
    private static let gb = 1_073_741_824.0

    private static func entry(_ path: String, _ size: Double, dir: Bool) -> JSONValue {
        let name = path.split(separator: "/").last.map(String.init) ?? path
        return .object(["path": .string(path), "name": .string(name), "size": .number(size), "dir": .bool(dir), "mtime": .number(1_765_000_000), "cloud": .bool(false)])
    }

    private static let items: [JSONValue] = [
        entry("/Users/demo/Library", 182 * gb, dir: true),
        entry("/Users/demo/work", 96 * gb, dir: true),
        entry("/Users/demo/Movies", 41 * gb, dir: true),
        entry("/Users/demo/Downloads", 23.5 * gb, dir: true),
        entry("/Users/demo/.gradle", 14.2 * gb, dir: true),
        entry("/Users/demo/Pictures", 9.1 * gb, dir: true),
        entry("/Users/demo/backup.zip", 6.4 * gb, dir: false),
        entry("/Users/demo/Documents", 3.3 * gb, dir: true),
        entry("/Users/demo/demo.mov", 1.2 * gb, dir: false),
    ]

    private static let total: Double = items.reduce(0) { $0 + ($1["size"]?.number ?? 0) }

    private static func volume(_ mount: String, _ label: String, _ fs: String, _ kind: String, _ total: Double, _ free: Double) -> JSONValue {
        .object([
            "mount": .string(mount), "label": .string(label), "fs": .string(fs), "kind": .string(kind),
            "network": .bool(false), "total": .number(total * gb), "free": .number(free * gb),
        ])
    }

    public static let replies: [String: JSONValue] = [
        "ccm:diskmap-volumes": .array([
            volume("/", "Macintosh HD", "apfs", "ssd", 994, 312),
            volume("/Volumes/Data", "Data", "exfat", "usb", 1863, 120),
        ]),
        "ccm:diskmap-status": .object([
            "scanning": .bool(false), "paused": .bool(false), "indexed": .bool(true),
            "roots": .array([.string("/Users/demo")]), "entries": .number(1_284_220),
        ]),
        "ccm:diskmap-children": .object(["path": .string("/Users/demo"), "size": .number(total), "total": .number(total), "items": .array(items)]),
        "ccm:diskmap-search": .object([
            "total": .number(2), "ms": .number(4),
            "items": .array([entry("/Users/demo/backup.zip", 6.4 * gb, dir: false), entry("/Users/demo/work/old-backup.zip", 2.1 * gb, dir: false)]),
        ]),
        "ccm:diskmap-scan": .object(["started": .bool(true)]),
        "ccm:diskmap-cancel": .object([:]),
        "ccm:diskmap-reveal": .object([:]),
    ]
}
