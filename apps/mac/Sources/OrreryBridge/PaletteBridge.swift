import Foundation
@preconcurrency import OrreryFFI

public enum PaletteBridge {
    public static func rank(_ query: String, _ items: [(label: String, rest: String)]) -> [Int] {
        let rows = items.map { OrreryFFI.paletteSearchable(label: $0.label, rest: $0.rest.isEmpty ? [] : [$0.rest]) }
        return OrreryFFI.paletteMatchText(items: rows, text: query).map(Int.init)
    }

    public static func matchFiles(_ files: [String], _ text: String, min: Int, limit: Int) -> [Int] {
        OrreryFFI.paletteMatchFiles(files: files, text: text, min: UInt32(clamping: min), limit: UInt32(clamping: limit)).hits.map { Int($0.index) }
    }

    public static func parsePrefix(_ query: String) -> (mode: String?, text: String) {
        let p = OrreryFFI.paletteParseNextPrefix(query: query)
        return (p.mode, p.text)
    }

    public static func scope(ofMode mode: String) -> String? { OrreryFFI.paletteScopeOfMode(mode: mode) }

    public static func cycle(_ scope: String, _ delta: Int) -> String {
        OrreryFFI.paletteCycleScope(current: scope, delta: Int32(clamping: delta))
    }

    public static func sessionBucket(_ status: SessionStatus) -> Int {
        let done = status == .idle || status == .done
        return Int(OrreryFFI.paletteSessionBucket(status: status.rawValue, attention: done ? "done" : nil, needs: status.needsOwner))
    }
}
