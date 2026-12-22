import XCTest
import OrreryBridge
@testable import FeatureDisk

final class DiskLogicTests: XCTestCase {
    func testSquarifyCoversAreaInProportionWithoutOverlap() {
        let sizes: [Double] = [6, 6, 4, 3, 2, 2, 1, 0, -1]
        let tiles = Treemap.layout(sizes, width: 600, height: 400)
        XCTAssertEqual(tiles.count, 7)
        let area = tiles.reduce(0) { $0 + $1.w * $1.h }
        XCTAssertEqual(area, 240_000, accuracy: 1)
        let big = tiles.first { $0.index == 0 }!
        XCTAssertEqual(big.w * big.h, 60_000, accuracy: 1)
        for t in tiles {
            XCTAssertGreaterThanOrEqual(t.x, -0.01)
            XCTAssertGreaterThanOrEqual(t.y, -0.01)
            XCTAssertLessThanOrEqual(t.x + t.w, 600.01)
            XCTAssertLessThanOrEqual(t.y + t.h, 400.01)
        }
        for (i, a) in tiles.enumerated() {
            for b in tiles[(i + 1)...] {
                let w = min(a.x + a.w, b.x + b.w) - max(a.x, b.x)
                let h = min(a.y + a.h, b.y + b.h) - max(a.y, b.y)
                XCTAssertFalse(w > 0.01 && h > 0.01, "tiles \(a.index) and \(b.index) overlap")
            }
        }
        XCTAssertEqual(Treemap.hit(tiles, x: big.x + 1, y: big.y + 1), 0)
        XCTAssertNil(Treemap.hit(tiles, x: 601, y: 1))
    }

    func testSquarifyDegenerateInputAndCap() {
        XCTAssertTrue(Treemap.layout([], width: 10, height: 10).isEmpty)
        XCTAssertTrue(Treemap.layout([1], width: 0, height: 10).isEmpty)
        XCTAssertEqual(Treemap.layout(Array(repeating: 1, count: Treemap.maxTiles + 10), width: 100, height: 100).count, Treemap.maxTiles)
    }

    func testFormatSize() {
        XCTAssertEqual(DiskFormat.size(nil), "-")
        XCTAssertEqual(DiskFormat.size(-1), "-")
        XCTAssertEqual(DiskFormat.size(512), "512 B")
        XCTAssertEqual(DiskFormat.size(1536), "1.5 KB")
        XCTAssertEqual(DiskFormat.size(1024 * 1024), "1 MB")
        XCTAssertEqual(DiskFormat.size(1024 * 1024 * 25), "25 MB")
        XCTAssertEqual(DiskFormat.size(1024 * 1023), "1,023 KB")
        XCTAssertEqual(DiskFormat.size(pow(1024, 4) * 2.5), "2.5 TB")
    }

    func testDurationPercentAndGroups() {
        XCTAssertEqual(DiskFormat.duration(ms: 65_000), "1:05")
        XCTAssertEqual(DiskFormat.duration(ms: 3_725_000), "1:02:05")
        XCTAssertEqual(DiskFormat.percentText(0, of: 10), "0%")
        XCTAssertEqual(DiskFormat.percentText(1, of: 10_000), "<0.1%")
        XCTAssertEqual(DiskFormat.percentText(1, of: 10), "10%")
        XCTAssertEqual(DiskFormat.percentText(5, of: 100), "5.0%")
        XCTAssertEqual(DiskFormat.percent(20, of: 10), 100)
        XCTAssertEqual(DiskGroup.of(dir: true, name: "a.png", kind: nil), .dir)
        XCTAssertEqual(DiskGroup.of(dir: false, name: "a.PNG", kind: nil), .media)
        XCTAssertEqual(DiskGroup.of(dir: false, name: "a.zip", kind: "other"), .archive)
        XCTAssertEqual(DiskGroup.of(dir: false, name: "a.bin", kind: "Document"), .doc)
        XCTAssertEqual(DiskGroup.of(dir: false, name: ".gitignore", kind: nil), .other)
    }

    func testPaths() {
        XCTAssertEqual(DiskPath.breadcrumbs("/usr/lib").map(\.path), ["/", "/usr", "/usr/lib"])
        XCTAssertEqual(DiskPath.breadcrumbs("C:\\Users\\jin").map(\.path), ["C:\\", "C:\\Users", "C:\\Users\\jin"])
        XCTAssertTrue(DiskPath.breadcrumbs("").isEmpty)
        XCTAssertEqual(DiskPath.parent("/usr"), "/")
        XCTAssertEqual(DiskPath.parent("/Users/jin/"), "/Users")
        XCTAssertNil(DiskPath.parent("usr"))
        XCTAssertTrue(DiskPath.isUnder("/a/b/", root: "/a/b"))
        XCTAssertFalse(DiskPath.isUnder("/Users2", root: "/Users"))
    }

    func testParseDTOTolerantly() {
        let vols = DiskDTO.volumes(JSONValue.parse(#"[{"mount":"/","total":10,"free":4,"network":true},{"label":"bad"}]"#)!)
        XCTAssertEqual(vols.count, 1)
        XCTAssertTrue(vols[0].network)
        XCTAssertEqual(vols[0].usedPct, 60, accuracy: 0.001)
        let ch = DiskDTO.children(JSONValue.parse(#"{"path":"/a","size":9,"total":9,"items":[{"path":"/a/b","name":"b","size":3,"dir":true,"mtime":5,"extra":1}]}"#)!)
        XCTAssertEqual(ch?.items.first?.size, 3)
        XCTAssertNil(DiskDTO.children(.null))
        XCTAssertEqual(DiskDTO.status(JSONValue.parse(#"{"scanning":true,"roots":["/"],"scannedAt":5}"#)!).scannedAt, 5)
        XCTAssertEqual(DiskDTO.status(.string("junk")), DiskStatus())
        let d = DiskDTO.delete(JSONValue.parse(#"{"done":[{"path":"/a","size":4}],"failed":[{"path":"/b","reason":"busy"}],"freed":4,"permanent":false}"#)!)
        XCTAssertEqual(d.done.count, 1)
        XCTAssertEqual(d.failed.first?.reason, "busy")
        XCTAssertEqual(d.freed, 4)
        XCTAssertEqual(DiskDTO.scanStarted(JSONValue.parse(#"{"started":false,"error":"busy"}"#)!).error, "busy")
        XCTAssertEqual(DiskDTO.deleteArgs(paths: ["/a"], permanent: true), [.object(["paths": .array([.string("/a")]), "permanent": .bool(true)])])
    }

    func testFixturesParse() {
        XCTAssertEqual(DiskDTO.volumes(DiskFixtures.replies["ccm:diskmap-volumes"]!).count, 2)
        func volume(_ mount: String, _ label: String = "") -> DiskVolume {
            DiskVolume(mount: mount, label: label, fs: "apfs", kind: "ssd", network: false, total: 1, free: 1)
        }
        let mounts = ["/", "/Volumes/Data", "/Volumes/Recovery", "/System/Volumes/VM", "/private/var/run/x", "/Library/Developer/CoreSimulator/Volumes/iOS", "/Users/a/Library/Developer/CoreSimulator/x"]
        XCTAssertEqual(mounts.map { volume($0) }.filter { !$0.isSystem }.map(\.mount), ["/", "/Volumes/Data"])
        XCTAssertEqual(volume("/", "/").title, "/")
        XCTAssertEqual(volume("/Volumes/Data", "Data").title, "Data (/Volumes/Data)")
        XCTAssertEqual(DiskDTO.children(DiskFixtures.replies["ccm:diskmap-children"]!)?.items.count, 9)
        XCTAssertEqual(DiskDTO.search(DiskFixtures.replies["ccm:diskmap-search"]!).items.count, 2)
    }
}
